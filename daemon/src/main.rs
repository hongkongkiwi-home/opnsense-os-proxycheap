mod config;
mod health;
mod lists;
mod lists_sync;
mod providers;
mod proxycheap_api;
mod render;
mod sync;

use crate::config::load_from_opnsense_xml;
use crate::health::{
    apply_congestion_check, apply_hysteresis, load_health_state, probe_proxy, save_health_state,
    DEFAULT_HEALTH_FILE, FAIL_THRESHOLD, PASS_THRESHOLD,
};
use crate::proxycheap_api::{AuthType, Protocol};
use crate::render::{render_pf_anchor, render_xray_config};
use serde_json::json;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

const DEFAULT_CONFIG_XML: &str = "/conf/config.xml";
const DEFAULT_PF_ANCHOR: &str = "/var/etc/proxycheap_pf.conf";
const XRAY_PID_FILE: &str = "/var/run/proxycheap-xray.pid";
const XRAY_LOG_FILE: &str = "/var/log/proxycheap-xray.log";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

fn reconfigure_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn temp_suffix() -> String {
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut rnd = [0u8; 8];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = f.read_exact(&mut rnd);
    }
    let hex: String = rnd.iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{}-{}", std::process::id(), seq, hex)
}

pub(crate) fn create_private_temp_file(
    label: &str,
    ext: &str,
    content: &[u8],
    mode: u32,
) -> Result<PathBuf, String> {
    use std::io::Write;
    let dir = Path::new("/var/run/proxycheap/tmp");
    let use_dir = if fs::create_dir_all(dir).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
        }
        dir.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    for _ in 0..8 {
        let path = use_dir.join(format!("pc-{label}-{}{ext}", temp_suffix()));
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(mode);
        }
        match opts.open(&path) {
            Ok(mut f) => {
                if let Err(e) = f.write_all(content) {
                    let _ = fs::remove_file(&path);
                    return Err(format!("write {}: {e}", path.display()));
                }
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("create {}: {e}", path.display())),
        }
    }
    Err("failed to allocate unique temp file".into())
}

pub(crate) fn write_atomic(path: &str, content: &str, mode: u32) -> Result<(), String> {
    use std::io::Write;
    let p = Path::new(path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let tmp = format!("{path}.tmp.{}", temp_suffix());
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(mode);
    }
    let mut f = opts.open(&tmp).map_err(|e| format!("create {tmp}: {e}"))?;
    if let Err(e) = f.write_all(content.as_bytes()) {
        drop(f);
        let _ = fs::remove_file(&tmp);
        return Err(format!("write {tmp}: {e}"));
    }
    let _ = f.sync_all();
    drop(f);
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("rename {tmp} -> {path}: {e}"));
    }
    Ok(())
}

fn is_xray_running() -> Option<u32> {
    let pid_str = fs::read_to_string(XRAY_PID_FILE).ok()?;
    let pid: u32 = pid_str.trim().parse().ok()?;
    let ok = Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        Some(pid)
    } else {
        None
    }
}

fn stop_xray() {
    if let Some(pid) = is_xray_running() {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status();
        for _ in 0..20 {
            if is_xray_running().is_none() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    let _ = fs::remove_file(XRAY_PID_FILE);
}

fn restart_xray(bin: &str, cfg_path: &str) -> Result<(), String> {
    stop_xray();
    if !Path::new(bin).is_file() {
        return Err(format!("xray binary not found at {bin}"));
    }
    // Dedicated daemonized xray instance isolated from os-stealth-tunnels's /usr/local/etc/rc.d/xray
    let status = Command::new("/usr/sbin/daemon")
        .args([
            "-f",
            "-o",
            XRAY_LOG_FILE,
            "-P",
            XRAY_PID_FILE,
            "-T",
            "proxycheap-xray",
            bin,
            "run",
            "-c",
            cfg_path,
        ])
        .status()
        .map_err(|e| format!("failed to launch proxycheap xray: {e}"))?;
    if !status.success() {
        return Err("daemon(8) failed to launch proxycheap xray".into());
    }
    Ok(())
}

fn cmd_reconfigure(config_xml: &str) -> Result<serde_json::Value, String> {
    let _guard = reconfigure_lock().lock().unwrap_or_else(|e| e.into_inner());
    let cfg = load_from_opnsense_xml(config_xml)?;
    if !cfg.general.enabled {
        stop_xray();
        let _ = Command::new("pfctl").args(["-a", "proxycheap", "-F", "all"]).status();
        return Ok(json!({ "ok": true, "enabled": false, "message": "Proxy-Cheap disabled; stopped xray and flushed PF anchor." }));
    }

    let health = load_health_state(DEFAULT_HEALTH_FILE);
    let xray_val = render_xray_config(&cfg, &health);
    let xray_json = serde_json::to_string_pretty(&xray_val).map_err(|e| e.to_string())?;
    write_atomic(&cfg.general.xray_config_path, &xray_json, 0o600)?;

    let pf_rules = render_pf_anchor(&cfg);
    write_atomic(DEFAULT_PF_ANCHOR, &pf_rules, 0o600)?;

    let mut xray_restarted = false;
    let mut xray_err = String::new();
    let needs_xray = cfg.general.transparent_enabled || cfg.general.local_proxy_enabled;
    if needs_xray {
        let test = Command::new(&cfg.general.xray_binary)
            .args(["-test", "-config", &cfg.general.xray_config_path])
            .output();
        match test {
            Ok(o) if o.status.success() => match restart_xray(&cfg.general.xray_binary, &cfg.general.xray_config_path) {
                Ok(()) => xray_restarted = true,
                Err(e) => xray_err = e,
            },
            Ok(o) => {
                xray_err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                if xray_err.is_empty() {
                    xray_err = String::from_utf8_lossy(&o.stdout).trim().to_string();
                }
            }
            Err(e) => xray_err = format!("xray -test spawn error: {e}"),
        }
    } else {
        stop_xray();
    }

    let pf_ok = Command::new("pfctl")
        .args(["-a", "proxycheap", "-f", DEFAULT_PF_ANCHOR])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    Ok(json!({
        "ok": xray_err.is_empty(),
        "enabled": true,
        "xray_restarted": xray_restarted,
        "xray_error": xray_err,
        "pf_loaded": pf_ok,
        "stealthtunnels_detected": cfg.stealthtunnels.installed,
    }))
}

fn cmd_healthcheck(config_xml: &str) -> Result<serde_json::Value, String> {
    let cfg = load_from_opnsense_xml(config_xml)?;
    let prev = load_health_state(DEFAULT_HEALTH_FILE);
    let mut next = BTreeMap::new();
    let mut changed = false;
    for (uuid, node) in &cfg.proxies {
        if !node.enabled {
            continue;
        }
        let raw = probe_proxy(node);
        let mut h = apply_hysteresis(prev.get(uuid), raw, FAIL_THRESHOLD, PASS_THRESHOLD);
        apply_congestion_check(prev.get(uuid), &mut h, node);
        let prev_healthy = prev.get(uuid).map(|p| p.healthy);
        if prev_healthy != Some(h.healthy) {
            changed = true;
        }
        next.insert(uuid.clone(), h);
    }
    save_health_state(DEFAULT_HEALTH_FILE, &next)?;
    if changed && cfg.general.enabled {
        let _ = cmd_reconfigure(config_xml);
    }
    Ok(json!({ "ok": true, "health": next, "changed": changed }))
}

fn get_arg_val(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let config_xml = get_arg_val(&args, "--config").unwrap_or_else(|| DEFAULT_CONFIG_XML.into());

    let res: Result<serde_json::Value, String> = match sub {
        "reconfigure" => cmd_reconfigure(&config_xml),
        "healthcheck" => cmd_healthcheck(&config_xml),
        "test-proxy" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg
                    .proxies
                    .get(&uuid)
                    .ok_or_else(|| format!("unknown proxy uuid '{uuid}'"))?;
                let h = probe_proxy(node);
                let mut state = load_health_state(DEFAULT_HEALTH_FILE);
                state.insert(uuid.clone(), h.clone());
                let _ = save_health_state(DEFAULT_HEALTH_FILE, &state);
                Ok(json!({ "ok": h.healthy, "uuid": uuid, "health": h }))
            })
        }
        "providers" => load_from_opnsense_xml(&config_xml).map(|cfg| providers::describe(&cfg)),
        "test-auth" => load_from_opnsense_xml(&config_xml).and_then(|cfg| sync::test_auth(&cfg)),
        "sync-account" => load_from_opnsense_xml(&config_xml).and_then(|cfg| {
            let no_php = args.iter().any(|a| a == "--no-php");
            sync::sync_account(&cfg, !no_php)
        }),
        "whitelist-wan" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_else(|| "all".into());
            load_from_opnsense_xml(&config_xml).and_then(|cfg| sync::whitelist_wan_for(&cfg, &uuid))
        }
        "change-protocol" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            let proto_s = get_arg_val(&args, "--protocol").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let proto: Protocol = proto_s.parse()?;
                let provider = sync::build_provider(&cfg)?;
                provider.change_protocol(&node.proxycheap_id, proto)?;
                Ok(json!({ "ok": true, "proxy_id": node.proxycheap_id, "protocol": proto.to_string() }))
            })
        }
        "change-auth-type" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            let auth_s = get_arg_val(&args, "--auth-type").unwrap_or_default();
            let ips_s = get_arg_val(&args, "--ips").unwrap_or_default();
            let ips: Vec<String> = ips_s
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let at: AuthType = auth_s.parse()?;
                let provider = sync::build_provider(&cfg)?;
                provider.change_auth_type(&node.proxycheap_id, at, &ips)?;
                Ok(json!({ "ok": true, "proxy_id": node.proxycheap_id, "auth_type": at.to_string() }))
            })
        }
        "rotate-ip" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let provider = sync::build_provider(&cfg)?;
                provider.rotate_ip(&node.proxycheap_id)?;
                Ok(json!({ "ok": true, "proxy_id": node.proxycheap_id }))
            })
        }
        "stats" => {
            let cfg = load_from_opnsense_xml(&config_xml).unwrap_or_default();
            let health = load_health_state(DEFAULT_HEALTH_FILE);
            let healthy = health.values().filter(|h| h.healthy).count();
            let account: serde_json::Value = fs::read_to_string(sync::DEFAULT_ACCOUNT_FILE)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(serde_json::Value::Null);
            Ok(json!({
                "ok": true,
                "enabled": cfg.general.enabled,
                "provider": cfg.general.provider,
                "provider_active": providers::canonical_id(&cfg.general.provider).unwrap_or(""),
                "xray_running": is_xray_running().is_some(),
                "xray_pid": is_xray_running(),
                "transparent_enabled": cfg.general.transparent_enabled,
                "local_proxy_enabled": cfg.general.local_proxy_enabled,
                "proxy_total": cfg.proxies.len(),
                "proxy_healthy": healthy,
                "stealthtunnels_installed": cfg.stealthtunnels.installed,
                "account": account,
            }))
        }
        "get-proxy" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let provider = sync::build_provider(&cfg)?;
                let proxy = provider.get_proxy(&node.proxycheap_id)?;
                Ok(json!({ "ok": true, "proxy": proxy }))
            })
        }
        "protocol-options" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let provider = sync::build_provider(&cfg)?;
                let opts = provider.protocol_options(&node.proxycheap_id)?;
                Ok(json!({ "ok": true, "options": opts }))
            })
        }
        "auth-type-options" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let provider = sync::build_provider(&cfg)?;
                let opts = provider.auth_type_options(&node.proxycheap_id)?;
                Ok(json!({ "ok": true, "options": opts }))
            })
        }
        "set-auto-extend" => {
            let uuid = get_arg_val(&args, "--uuid").unwrap_or_default();
            let enabled_s = get_arg_val(&args, "--enabled").unwrap_or_else(|| "0".into());
            let enabled = matches!(enabled_s.trim(), "1" | "true" | "yes" | "on");
            load_from_opnsense_xml(&config_xml).and_then(|cfg| {
                let node = cfg.proxies.get(&uuid).ok_or("unknown proxy uuid")?;
                let provider = sync::build_provider(&cfg)?;
                provider.set_auto_extend(&node.proxycheap_id, enabled)?;
                Ok(json!({ "ok": true, "proxy_id": node.proxycheap_id, "auto_extend": enabled }))
            })
        }
        "sync-lists" => load_from_opnsense_xml(&config_xml).map(|cfg| {
            let only = get_arg_val(&args, "--list");
            let force = args.iter().any(|a| a == "--force");
            lists_sync::sync_lists(&cfg, only.as_deref(), force)
        }),
        "list-presets" => Ok(lists::catalog_json_summary()),
        "serve" => {
            let _ = cmd_reconfigure(&config_xml);
            let mut last_health = Instant::now();
            let mut last_sync = Instant::now();
            let mut last_lists = Instant::now();
            loop {
                thread::sleep(Duration::from_secs(10));
                let cfg = match load_from_opnsense_xml(&config_xml) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                if !cfg.general.enabled {
                    continue;
                }
                let h_int = cfg.general.healthcheck_interval.max(15);
                if cfg.general.healthcheck_enabled && last_health.elapsed() >= Duration::from_secs(h_int) {
                    let _ = cmd_healthcheck(&config_xml);
                    last_health = Instant::now();
                }
                let s_mins = cfg.general.auto_sync_interval_mins;
                if s_mins > 0 && last_sync.elapsed() >= Duration::from_secs(s_mins.saturating_mul(60)) {
                    let _ = sync::sync_account(&cfg, true);
                    last_sync = Instant::now();
                }
                if cfg.general.lists_auto_sync_enabled && last_lists.elapsed() >= Duration::from_secs(3600) {
                    let summary = lists_sync::sync_lists(&cfg, None, false);
                    if summary.get("synced").and_then(|v| v.as_u64()).unwrap_or(0) > 0 {
                        let _ = cmd_reconfigure(&config_xml);
                    }
                    last_lists = Instant::now();
                }
            }
        }
        "help" | "-h" | "--help" => {
            println!("proxycheap-daemon <serve|reconfigure|healthcheck|test-proxy|test-auth|sync-account|whitelist-wan|get-proxy|protocol-options|change-protocol|auth-type-options|change-auth-type|set-auto-extend|rotate-ip|sync-lists|stats|list-presets|providers> [--config /conf/config.xml]");
            exit(0);
        }
        other => Err(format!("unknown subcommand '{other}'")),
    };

    match res {
        Ok(val) => {
            println!("{}", serde_json::to_string_pretty(&val).unwrap_or_else(|_| "{}".into()));
        }
        Err(err) => {
            let payload = json!({ "ok": false, "error": err });
            println!("{payload}");
        }
    }
}
