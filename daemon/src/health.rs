use crate::config::UpstreamProxyConfig;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::net::ToSocketAddrs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const DEFAULT_HEALTH_FILE: &str = "/var/db/proxycheap_health.json";
pub const FAIL_THRESHOLD: u32 = 2;
pub const PASS_THRESHOLD: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProxyHealth {
    pub healthy: bool,
    pub latency_ms: Option<u64>,
    pub exit_ip: String,
    pub checked_at: u64,
    pub error: String,
    #[serde(default)]
    pub consecutive_fails: u32,
    #[serde(default)]
    pub consecutive_passes: u32,
    #[serde(default)]
    pub active_connections: u32,
    #[serde(default)]
    pub congested: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedRoute {
    pub mode: String,         // "direct" | "proxy" | "block"
    pub outbound_tag: String, // "direct" | "block" | "proxy-<tag>"
    pub active_proxy_uuid: Option<String>,
    pub failed_over: bool,
    pub policy: String,
}

pub fn outbound_tag(tag: &str) -> String {
    let clean: String = tag
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() {
        "direct".to_string()
    } else {
        format!("proxy-{trimmed}")
    }
}

fn health_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

pub fn load_health_state<P: AsRef<Path>>(path: P) -> BTreeMap<String, ProxyHealth> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_health_state<P: AsRef<Path>>(
    path: P,
    state: &BTreeMap<String, ProxyHealth>,
) -> Result<(), String> {
    let _g = health_lock().lock().unwrap_or_else(|e| e.into_inner());
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    crate::write_atomic(&path.as_ref().to_string_lossy(), &json, 0o600)
}

pub fn apply_congestion_check(
    prev: Option<&ProxyHealth>,
    health: &mut ProxyHealth,
    node: &UpstreamProxyConfig,
) {
    let was = prev.map(|p| p.congested).unwrap_or(false);
    let pct = if node.max_connections > 0 {
        health.active_connections as f64 / node.max_connections as f64
    } else {
        0.0
    };
    health.congested = if was { pct >= 0.75 } else { pct >= 0.90 };
}

pub fn apply_hysteresis(
    prev: Option<&ProxyHealth>,
    mut probe: ProxyHealth,
    fail_threshold: u32,
    pass_threshold: u32,
) -> ProxyHealth {
    let fail_th = fail_threshold.max(1);
    let pass_th = pass_threshold.max(1);
    let Some(p) = prev else {
        probe.consecutive_fails = if probe.healthy { 0 } else { 1 };
        probe.consecutive_passes = if probe.healthy { 1 } else { 0 };
        return probe;
    };

    if probe.healthy {
        probe.consecutive_passes = p.consecutive_passes.saturating_add(1);
        probe.consecutive_fails = 0;
        if !p.healthy && probe.consecutive_passes < pass_th {
            probe.healthy = false;
            probe.error = format!("recovering ({}/{})", probe.consecutive_passes, pass_th);
        }
    } else {
        probe.consecutive_fails = p.consecutive_fails.saturating_add(1);
        probe.consecutive_passes = 0;
        if p.healthy && probe.consecutive_fails < fail_th {
            probe.healthy = true;
            if probe.latency_ms.is_none() {
                probe.latency_ms = p.latency_ms;
            }
            if probe.exit_ip.is_empty() {
                probe.exit_ip = p.exit_ip.clone();
            }
        }
    }
    probe
}

pub fn build_chain_from(
    primary_uuid: &str,
    fallback_uuid: &str,
    proxies: &BTreeMap<String, UpstreamProxyConfig>,
) -> Vec<String> {
    let mut chain = Vec::new();
    let mut visited = HashSet::new();

    if !primary_uuid.is_empty() && proxies.contains_key(primary_uuid) {
        visited.insert(primary_uuid.to_string());
        chain.push(primary_uuid.to_string());
    }
    if !fallback_uuid.is_empty()
        && proxies.contains_key(fallback_uuid)
        && visited.insert(fallback_uuid.to_string())
    {
        chain.push(fallback_uuid.to_string());
    }

    for start in [primary_uuid, fallback_uuid] {
        if start.is_empty() || !proxies.contains_key(start) {
            continue;
        }
        let mut cursor = start.to_string();
        let mut cvis = HashSet::new();
        cvis.insert(cursor.clone());
        for _ in 0..8 {
            let next = match proxies.get(&cursor) {
                Some(n) if !n.fallback_proxy_uuid.is_empty() => n.fallback_proxy_uuid.clone(),
                _ => break,
            };
            if !proxies.contains_key(&next) || !cvis.insert(next.clone()) {
                break;
            }
            if visited.insert(next.clone()) {
                chain.push(next.clone());
            }
            cursor = next;
        }
    }
    chain
}

pub fn resolve_proxy_target(
    primary_uuid: &str,
    fallback_uuid: &str,
    policy: &str,
    proxies: &BTreeMap<String, UpstreamProxyConfig>,
    health: &BTreeMap<String, ProxyHealth>,
) -> ResolvedRoute {
    let effective_policy = if policy.is_empty() {
        "fallback_then_direct"
    } else {
        policy
    };
    if primary_uuid.is_empty() {
        return ResolvedRoute {
            mode: "direct".into(),
            outbound_tag: "direct".into(),
            active_proxy_uuid: None,
            failed_over: false,
            policy: effective_policy.into(),
        };
    }

    if effective_policy == "direct_only" {
        return ResolvedRoute {
            mode: "direct".into(),
            outbound_tag: "direct".into(),
            active_proxy_uuid: None,
            failed_over: false,
            policy: effective_policy.into(),
        };
    }

    let chain = build_chain_from(primary_uuid, fallback_uuid, proxies);
    for (idx, uuid) in chain.iter().enumerate() {
        let Some(node) = proxies.get(uuid) else {
            continue;
        };
        if !node.enabled || node.host.trim().is_empty() || node.port == 0 {
            continue;
        }
        let h = health.get(uuid);
        let is_healthy = h.map(|x| x.healthy).unwrap_or(true);
        let is_congested = h.map(|x| x.congested).unwrap_or(false)
            && node.overload_action == "failover_next";
        if is_healthy && !is_congested {
            return ResolvedRoute {
                mode: "proxy".into(),
                outbound_tag: outbound_tag(&node.tag),
                active_proxy_uuid: Some(uuid.clone()),
                failed_over: idx > 0,
                policy: effective_policy.into(),
            };
        }
    }

    if effective_policy == "fallback_then_block" {
        ResolvedRoute {
            mode: "block".into(),
            outbound_tag: "block".into(),
            active_proxy_uuid: None,
            failed_over: true,
            policy: effective_policy.into(),
        }
    } else {
        ResolvedRoute {
            mode: "direct".into(),
            outbound_tag: "direct".into(),
            active_proxy_uuid: None,
            failed_over: true,
            policy: effective_policy.into(),
        }
    }
}

pub fn count_active_connections(node: &UpstreamProxyConfig) -> u32 {
    if node.host.is_empty() || node.port == 0 {
        return 0;
    }
    let out = match Command::new("pfctl").arg("-ss").output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => return 0,
    };
    let mut hosts = vec![node.host.clone()];
    if let Ok(addrs) = (node.host.as_str(), node.port).to_socket_addrs() {
        for addr in addrs {
            let ip = addr.ip().to_string();
            if !hosts.contains(&ip) {
                hosts.push(ip);
            }
        }
    }
    let mut needles = Vec::new();
    for h in &hosts {
        needles.push(format!("{}:{}", h, node.port));
        needles.push(format!("[{}]:{}", h, node.port));
        needles.push(format!("{}[{}]", h, node.port));
    }
    out.lines()
        .filter(|line| {
            let active = line.contains("ESTABLISHED")
                || line.contains("SINGLE:MULTIPLE")
                || line.contains("MULTIPLE:SINGLE");
            active && line.split_whitespace().any(|tok| needles.iter().any(|n| tok == n))
        })
        .count() as u32
}

fn curl_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' | '\n' | '\0' => {}
            _ => out.push(c),
        }
    }
    out
}

pub fn probe_proxy(node: &UpstreamProxyConfig) -> ProxyHealth {
    let checked_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if node.host.trim().is_empty() || node.port == 0 {
        return ProxyHealth {
            healthy: false,
            checked_at,
            error: "missing host or port".into(),
            ..Default::default()
        };
    }
    let url = if node.health_check_url.trim().is_empty() {
        "https://1.1.1.1/cdn-cgi/trace"
    } else {
        node.health_check_url.trim()
    };
    let scheme = if node.protocol.eq_ignore_ascii_case("http") {
        "http"
    } else {
        "socks5h"
    };
    let host_fmt = if node.host.contains(':') && !node.host.starts_with('[') {
        format!("[{}]", node.host.trim())
    } else {
        node.host.trim().to_string()
    };
    let proxy_url = format!("{}://{}:{}", scheme, host_fmt, node.port);

    let mut cfg = format!(
        "url = \"{}\"\nproxy = \"{}\"\n",
        curl_escape(url),
        curl_escape(&proxy_url)
    );
    if !node.username.trim().is_empty() || !node.password.is_empty() {
        cfg.push_str(&format!(
            "proxy-user = \"{}:{}\"\n",
            curl_escape(&node.username),
            curl_escape(&node.password)
        ));
    }

    let start = Instant::now();
    let mut child = match Command::new("curl")
        .args(["-sS", "-f", "--max-time", "12", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return ProxyHealth {
                healthy: false,
                checked_at,
                error: format!("curl spawn error: {e}"),
                ..Default::default()
            }
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(cfg.as_bytes());
    }
    let out = match child.wait_with_output() {
        Ok(o) => o,
        Err(e) => {
            return ProxyHealth {
                healthy: false,
                checked_at,
                error: format!("curl wait error: {e}"),
                ..Default::default()
            }
        }
    };
    let latency_ms = start.elapsed().as_millis() as u64;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return ProxyHealth {
            healthy: false,
            latency_ms: Some(latency_ms),
            checked_at,
            error: if err.is_empty() {
                "probe failed".into()
            } else {
                err
            },
            ..Default::default()
        };
    }

    let body = String::from_utf8_lossy(&out.stdout);
    let mut exit_ip = String::new();
    for line in body.lines() {
        if let Some(ip) = line.strip_prefix("ip=") {
            exit_ip = ip.trim().to_string();
            break;
        }
    }
    if exit_ip.is_empty() {
        let trimmed = body.trim();
        if trimmed.len() <= 64 {
            exit_ip = trimmed.to_string();
        }
    }

    ProxyHealth {
        healthy: true,
        latency_ms: Some(latency_ms),
        exit_ip,
        checked_at,
        error: String::new(),
        active_connections: count_active_connections(node),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(uuid: &str, tag: &str, fb: &str) -> UpstreamProxyConfig {
        UpstreamProxyConfig {
            uuid: uuid.into(),
            enabled: true,
            tag: tag.into(),
            host: "1.2.3.4".into(),
            port: 1080,
            overload_action: "failover_next".into(),
            fallback_proxy_uuid: fb.into(),
            ..Default::default()
        }
    }

    #[test]
    fn failover_chain_handles_cycles_and_killswitch() {
        let mut map = BTreeMap::new();
        map.insert("p1".into(), mk("p1", "us", "p2"));
        map.insert("p2".into(), mk("p2", "uk", "p1"));

        let mut health = BTreeMap::new();
        health.insert("p1".into(), ProxyHealth { healthy: true, ..Default::default() });
        health.insert("p2".into(), ProxyHealth { healthy: true, ..Default::default() });

        let r1 = resolve_proxy_target("p1", "", "fallback_then_block", &map, &health);
        assert_eq!(r1.outbound_tag, "proxy-us");
        assert!(!r1.failed_over);

        health.get_mut("p1").unwrap().healthy = false;
        let r2 = resolve_proxy_target("p1", "", "fallback_then_block", &map, &health);
        assert_eq!(r2.outbound_tag, "proxy-uk");
        assert!(r2.failed_over);

        health.get_mut("p2").unwrap().healthy = false;
        let r3 = resolve_proxy_target("p1", "", "fallback_then_block", &map, &health);
        assert_eq!(r3.mode, "block");
        assert_eq!(r3.outbound_tag, "block");

        let r4 = resolve_proxy_target("p1", "", "fallback_then_direct", &map, &health);
        assert_eq!(r4.mode, "direct");
        assert_eq!(r4.outbound_tag, "direct");
    }

    #[test]
    fn hysteresis_prevents_flapping() {
        let prev = ProxyHealth { healthy: true, ..Default::default() };
        let fail1 = ProxyHealth { healthy: false, ..Default::default() };
        let after1 = apply_hysteresis(Some(&prev), fail1.clone(), 2, 2);
        assert!(after1.healthy);
        assert_eq!(after1.consecutive_fails, 1);
        let after2 = apply_hysteresis(Some(&after1), fail1, 2, 2);
        assert!(!after2.healthy);
        assert_eq!(after2.consecutive_fails, 2);
    }

    #[test]
    fn congestion_uses_90_75_hysteresis() {
        let mut node = mk("p1", "us", "");
        node.max_connections = 100;
        let mut h = ProxyHealth { healthy: true, active_connections: 90, ..Default::default() };
        apply_congestion_check(None, &mut h, &node);
        assert!(h.congested);
        let mut h2 = ProxyHealth { healthy: true, active_connections: 80, ..Default::default() };
        apply_congestion_check(Some(&h), &mut h2, &node);
        assert!(h2.congested);
        let mut h3 = ProxyHealth { healthy: true, active_connections: 74, ..Default::default() };
        apply_congestion_check(Some(&h2), &mut h3, &node);
        assert!(!h3.congested);
    }
}
