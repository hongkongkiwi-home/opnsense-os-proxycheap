use crate::config::PluginConfig;
use crate::providers::{self, ProxyProvider};
use crate::proxycheap_api::{jwt_expiry, normalize_session_token, now_unix, Proxy};
use serde_json::{json, Value};
use std::process::Command;

pub const DEFAULT_ACCOUNT_FILE: &str = "/var/db/proxycheap_account.json";
pub const DEFAULT_SYNC_PAYLOAD: &str = "/var/db/proxycheap_sync_payload.json";
const SYNC_PROXIES_PHP: &str = "/usr/local/opnsense/scripts/OPNsense/ProxyCheap/sync_proxies.php";
const SYNC_STEALTHTUNNELS_PHP: &str = "/usr/local/opnsense/scripts/OPNsense/ProxyCheap/sync_stealthtunnels.php";

pub fn detect_wan_ipv4() -> Option<String> {
    let out = Command::new("curl")
        .args(["-sS", "-4", "--max-time", "8", "https://api.ipify.org"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if ip.parse::<std::net::Ipv4Addr>().is_ok() {
        Some(ip)
    } else {
        None
    }
}

/// Build the provider selected in `general.provider`.
pub fn build_provider(cfg: &PluginConfig) -> Result<Box<dyn ProxyProvider>, String> {
    providers::build(cfg)
}

pub fn test_auth(cfg: &PluginConfig) -> Result<Value, String> {
    let provider = build_provider(cfg)?;
    let descriptor = provider.descriptor();
    let caps = descriptor.capabilities;
    let method = provider.auth_method();
    let jwt_exp = if method == "session-token" {
        jwt_expiry(&normalize_session_token(&cfg.general.session_token))
    } else {
        None
    };
    if let Some(exp) = jwt_exp {
        if exp <= now_unix() {
            return Err("Dashboard session JWT has expired; refresh it and retry.".into());
        }
    }
    // Prove the credentials against whichever operation the provider exposes:
    // account balance when it has one, otherwise the proxy list itself.
    let (balance, proxy_count) = if caps.balance {
        let bal = provider.get_balance()?;
        (bal.get("balance").cloned().unwrap_or(Value::Null), None)
    } else {
        (Value::Null, Some(provider.list_proxies()?.len()))
    };
    let summary = json!({
        "ok": true,
        "provider": descriptor.id,
        "provider_name": descriptor.display_name,
        "auth_method": method,
        "balance": balance,
        "proxy_count": proxy_count,
        "session_expires_at": jwt_exp,
        "checked_at": now_unix(),
    });
    let _ = crate::write_atomic(
        DEFAULT_ACCOUNT_FILE,
        &serde_json::to_string_pretty(&summary).unwrap_or_default(),
        0o600,
    );
    Ok(summary)
}

pub fn sync_account(cfg: &PluginConfig, invoke_php: bool) -> Result<Value, String> {
    let provider = build_provider(cfg)?;
    let descriptor = provider.descriptor();
    let caps = descriptor.capabilities;
    let method = provider.auth_method();
    let jwt_exp = if method == "session-token" {
        jwt_expiry(&normalize_session_token(&cfg.general.session_token))
    } else {
        None
    };
    let balance = if caps.balance {
        provider.get_balance()?.get("balance").cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    let mut proxies: Vec<Proxy> = provider.list_proxies()?;

    let mut whitelisted_wan = String::new();
    let mut whitelist_updates = 0u32;
    if cfg.general.auto_whitelist_wan && caps.whitelist_ip {
        if let Some(wan_ip) = detect_wan_ipv4() {
            whitelisted_wan = wan_ip.clone();
            for p in &mut proxies {
                let is_wl = p
                    .authentication
                    .as_ref()
                    .map(|a| {
                        let has_user = a.username.as_deref().is_some_and(|u| !u.is_empty());
                        !a.whitelisted_ips.is_empty() || !has_user
                    })
                    .unwrap_or(false);
                if is_wl {
                    let mut ips = p
                        .authentication
                        .as_ref()
                        .map(|a| a.whitelisted_ips.clone())
                        .unwrap_or_default();
                    if !ips.contains(&wan_ip) {
                        ips.push(wan_ip.clone());
                        if let Ok(updated) = provider.update_whitelist(&p.id, &ips) {
                            *p = updated;
                            whitelist_updates += 1;
                        }
                    }
                }
            }
        }
    }

    let account_summary = json!({
        "ok": true,
        "provider": descriptor.id,
        "provider_name": descriptor.display_name,
        "auth_method": method,
        "balance": balance,
        "proxy_count": proxies.len(),
        "session_expires_at": jwt_exp,
        "wan_ip": whitelisted_wan,
        "whitelist_updates": whitelist_updates,
        "synced_at": now_unix(),
    });
    let _ = crate::write_atomic(
        DEFAULT_ACCOUNT_FILE,
        &serde_json::to_string_pretty(&account_summary).unwrap_or_default(),
        0o600,
    );

    let payload = json!({
        "synced_at": now_unix(),
        "provider": descriptor.id,
        "balance": balance,
        "proxies": proxies,
    });
    let payload_str = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    crate::write_atomic(DEFAULT_SYNC_PAYLOAD, &payload_str, 0o600)?;

    let mut php_sync_result = Value::Null;
    let mut stealthtunnels_sync_result = Value::Null;
    if invoke_php {
        if std::path::Path::new(SYNC_PROXIES_PHP).is_file() {
            let out = Command::new("php")
                .args([SYNC_PROXIES_PHP, DEFAULT_SYNC_PAYLOAD])
                .output()
                .map_err(|e| format!("failed to run sync_proxies.php: {e}"))?;
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            php_sync_result = serde_json::from_str(&txt).unwrap_or_else(|_| json!({ "raw": txt, "ok": out.status.success() }));
        }
        if cfg.general.sync_to_stealthtunnels && std::path::Path::new(SYNC_STEALTHTUNNELS_PHP).is_file() {
            let out = Command::new("php")
                .args([SYNC_STEALTHTUNNELS_PHP, DEFAULT_SYNC_PAYLOAD])
                .output()
                .map_err(|e| format!("failed to run sync_stealthtunnels.php: {e}"))?;
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            stealthtunnels_sync_result = serde_json::from_str(&txt).unwrap_or_else(|_| json!({ "raw": txt, "ok": out.status.success() }));
        }
    }

    Ok(json!({
        "ok": true,
        "account": account_summary,
        "sync": php_sync_result,
        "stealthtunnels_sync": stealthtunnels_sync_result,
    }))
}

pub fn whitelist_wan_for(cfg: &PluginConfig, target_uuid: &str) -> Result<Value, String> {
    let wan_ip = detect_wan_ipv4()
        .ok_or_else(|| "could not detect router public WAN IPv4".to_string())?;
    let provider = build_provider(cfg)?;
    if !provider.descriptor().capabilities.whitelist_ip {
        return Err(format!(
            "provider '{}' does not support IP whitelisting",
            provider.descriptor().id
        ));
    }
    let mut updated = Vec::new();
    let mut errors = Vec::new();

    for (uuid, p) in &cfg.proxies {
        if target_uuid != "all" && uuid != target_uuid {
            continue;
        }
        if p.proxycheap_id.trim().is_empty() {
            continue;
        }
        let mut ips: Vec<String> = p
            .whitelisted_ips
            .split(|c: char| c == ',' || c.is_whitespace())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !ips.contains(&wan_ip) {
            ips.push(wan_ip.clone());
        }
        match provider.update_whitelist(&p.proxycheap_id, &ips) {
            Ok(_) => updated.push(p.proxycheap_id.clone()),
            Err(e) => errors.push(json!({ "proxy_id": p.proxycheap_id, "error": e })),
        }
    }
    Ok(json!({
        "ok": errors.is_empty(),
        "wan_ip": wan_ip,
        "updated": updated,
        "errors": errors,
    }))
}
