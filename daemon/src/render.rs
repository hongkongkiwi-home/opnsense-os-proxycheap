use crate::config::{PluginConfig, RoutingRuleSpec, SourceRuleConfig, UpstreamProxyConfig};
use crate::health::{outbound_tag, resolve_proxy_target, ProxyHealth, ResolvedRoute};
use crate::lists::{parse_inline_entries, resolve_list_entries, split_domain_entry, split_entries_by_type};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub fn sanitize_single_line(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == '\r' || c == '\n' || c.is_ascii_control() {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn is_safe_pf_iface(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
}

pub fn is_safe_pf_host_or_cidr(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() || t.len() > 64 {
        return false;
    }
    let (addr, mask) = match t.split_once('/') {
        Some((a, m)) => (a, Some(m)),
        None => (t, None),
    };
    let addr_ok = addr.parse::<std::net::IpAddr>().is_ok()
        || (!addr.is_empty()
            && addr
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'));
    let mask_ok = match mask {
        Some(m) => m.parse::<u8>().map(|n| n <= 128).unwrap_or(false),
        None => true,
    };
    addr_ok && mask_ok
}

pub fn is_safe_pf_alias(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn is_excluded_tunnel_iface(cfg: &PluginConfig, dev: &str) -> bool {
    const EXCLUDED_PREFIXES: &[&str] = &[
        "awg",
        "tailscale",
        "zt",
        "wg",
        "ovpn",
        "tun",
        "tap",
        "gif",
        "gre",
        "enc",
        "lo",
        "pflog",
        "pfsync",
        "ipsec",
    ];
    if EXCLUDED_PREFIXES.iter().any(|p| dev.starts_with(p)) {
        return true;
    }
    !cfg.stealthtunnels.awg_interface.is_empty() && dev == cfg.stealthtunnels.awg_interface
}

fn resolve_source_ips(cfg: &PluginConfig, rule: &SourceRuleConfig) -> Vec<String> {
    match rule.match_type.as_str() {
        "cidr" => rule
            .source_value
            .split(|c: char| c == ',' || c.is_whitespace())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        "alias" => cfg
            .aliases
            .get(rule.source_value.trim())
            .cloned()
            .unwrap_or_default(),
        "interface" => {
            if let Some(iface) = cfg.interfaces.get(rule.source_value.trim()) {
                if !iface.ipaddr.is_empty() && !iface.subnet.is_empty() {
                    return vec![format!("{}/{}", iface.ipaddr, iface.subnet)];
                }
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn render_xray_proxy_outbound(node: &UpstreamProxyConfig) -> Value {
    let tag = outbound_tag(&node.tag);
    let mut server = json!({
        "address": node.host.trim(),
        "port": node.port,
    });
    if !node.username.trim().is_empty() || !node.password.is_empty() {
        server["users"] = json!([{
            "user": node.username.trim(),
            "pass": node.password,
        }]);
    }
    let protocol = if node.protocol.eq_ignore_ascii_case("http") {
        "http"
    } else {
        "socks"
    };
    json!({
        "tag": tag,
        "protocol": protocol,
        "settings": {
            "servers": [server]
        }
    })
}

fn emit_target_rules(
    out: &mut Vec<Value>,
    source_ips: Option<&[String]>,
    inbound_tags: Option<&[String]>,
    domains: &[String],
    ips: &[String],
    route: &ResolvedRoute,
    proxies: &BTreeMap<String, UpstreamProxyConfig>,
) {
    let active_node = route
        .active_proxy_uuid
        .as_ref()
        .and_then(|u| proxies.get(u));
    let active_family = active_node
        .map(|n| n.ip_family.as_str())
        .unwrap_or("dual_stack");
    let active_udp = active_node.map(|n| n.udp_enabled).unwrap_or(true);

    let push_one = |out: &mut Vec<Value>, ds: Option<&[String]>, is: Option<&[String]>| {
        if route.outbound_tag != "block" && route.outbound_tag != "direct" && !active_udp {
            let mut r = json!({
                "type": "field",
                "network": "udp",
                "outboundTag": "block"
            });
            if let Some(s) = source_ips {
                r["source"] = json!(s);
            }
            if let Some(ib) = inbound_tags {
                r["inboundTag"] = json!(ib);
            }
            if let Some(d) = ds {
                r["domain"] = json!(d);
            }
            if let Some(i) = is {
                r["ip"] = json!(i);
            }
            out.push(r);
        }
        if route.outbound_tag != "block"
            && route.outbound_tag != "direct"
            && active_family == "ipv4_only"
            && ds.is_some()
        {
            let mut rb = json!({
                "type": "field",
                "ip": ["::/0"],
                "outboundTag": "block"
            });
            if let Some(s) = source_ips {
                rb["source"] = json!(s);
            }
            if let Some(ib) = inbound_tags {
                rb["inboundTag"] = json!(ib);
            }
            if let Some(d) = ds {
                rb["domain"] = json!(d);
            }
            out.push(rb);
        }
        let mut r = json!({
            "type": "field",
            "outboundTag": route.outbound_tag
        });
        if let Some(s) = source_ips {
            r["source"] = json!(s);
        }
        if let Some(ib) = inbound_tags {
            r["inboundTag"] = json!(ib);
        }
        if let Some(d) = ds {
            r["domain"] = json!(d);
        }
        if let Some(i) = is {
            r["ip"] = json!(i);
        }
        out.push(r);
    };

    if !domains.is_empty() {
        let ds: Vec<String> = domains
            .iter()
            .map(|d| {
                let (k, v) = split_domain_entry(d);
                format!("{k}:{v}")
            })
            .collect();
        push_one(out, Some(&ds), None);
    }
    if !ips.is_empty() {
        push_one(out, None, Some(ips));
    }
    if domains.is_empty() && ips.is_empty() {
        push_one(out, None, None);
    }
}

fn emit_profile_rules(
    out: &mut Vec<Value>,
    cfg: &PluginConfig,
    health: &BTreeMap<String, ProxyHealth>,
    rules: &[RoutingRuleSpec],
    source_ips: Option<&[String]>,
    inbound_tags: Option<&[String]>,
    has_cidr_split: &mut bool,
) {
    for rule in rules {
        let entries = if rule.list == "manual" || !rule.entries.is_empty() {
            parse_inline_entries(&rule.entries.join("\n"))
        } else {
            resolve_list_entries(cfg, &rule.list)
        };
        if entries.is_empty() {
            continue;
        }
        let (v4, v6, domains) = split_entries_by_type(&entries);
        let mut ips = Vec::with_capacity(v4.len() + v6.len());
        ips.extend(v4);
        ips.extend(v6);
        if !ips.is_empty() {
            *has_cidr_split = true;
        }
        if domains.is_empty() && ips.is_empty() {
            continue;
        }
        let policy = if rule.failover_policy.is_empty() || rule.failover_policy == "inherit" {
            cfg.general.failover_policy.as_str()
        } else {
            rule.failover_policy.as_str()
        };
        let route = match rule.action.as_str() {
            "direct" | "client_direct" => ResolvedRoute {
                mode: "direct".into(),
                outbound_tag: "direct".into(),
                active_proxy_uuid: None,
                failed_over: false,
                policy: policy.into(),
            },
            "block" | "reject" => ResolvedRoute {
                mode: "block".into(),
                outbound_tag: "block".into(),
                active_proxy_uuid: None,
                failed_over: false,
                policy: policy.into(),
            },
            _ => resolve_proxy_target(
                &rule.proxy,
                &cfg.general.default_fallback_proxy_uuid,
                policy,
                &cfg.proxies,
                health,
            ),
        };
        emit_target_rules(
            out,
            source_ips,
            inbound_tags,
            &domains,
            &ips,
            &route,
            &cfg.proxies,
        );
    }
}

pub fn render_xray_config(
    cfg: &PluginConfig,
    health: &BTreeMap<String, ProxyHealth>,
) -> Value {
    let g = &cfg.general;
    let mut inbounds: Vec<Value> = Vec::new();
    let mut routing_rules: Vec<Value> = Vec::new();
    let mut has_cidr_split = false;

    let api_port = if g.xray_api_port > 0 {
        g.xray_api_port
    } else {
        10086
    };
    inbounds.push(json!({
        "tag": "api",
        "listen": "127.0.0.1",
        "port": api_port,
        "protocol": "dokodemo-door",
        "settings": { "address": "127.0.0.1" }
    }));

    routing_rules.push(json!({
        "type": "field",
        "inboundTag": ["api"],
        "outboundTag": "api"
    }));

    // SSRF guard: block loopback destinations
    routing_rules.push(json!({
        "type": "field",
        "ip": ["127.0.0.0/8", "::1/128"],
        "outboundTag": "block"
    }));

    // Anti-loop & anti-lockout: bypass upstream proxy IPs, Proxy-Cheap API, Tailscale/ZeroTier, and LAN/private CIDRs
    let mut bypass_ips = vec![
        "10.0.0.0/8".to_string(),
        "172.16.0.0/12".to_string(),
        "192.168.0.0/16".to_string(),
        "100.64.0.0/10".to_string(),
        "169.254.0.0/16".to_string(),
        "198.18.0.0/15".to_string(),
        "224.0.0.0/4".to_string(),
        "240.0.0.0/4".to_string(),
        "fc00::/7".to_string(),
        "fd7a:115c:a1e0::/48".to_string(),
        "fe80::/10".to_string(),
        "ff00::/8".to_string(),
    ];
    for node in cfg.proxies.values() {
        for cand in [node.host.trim(), node.public_ip.trim()] {
            if let Ok(ip) = cand.parse::<std::net::IpAddr>() {
                let cidr = match ip {
                    std::net::IpAddr::V4(_) => format!("{ip}/32"),
                    std::net::IpAddr::V6(_) => format!("{ip}/128"),
                };
                if !bypass_ips.contains(&cidr) {
                    bypass_ips.push(cidr);
                }
            }
        }
    }
    routing_rules.push(json!({
        "type": "field",
        "ip": bypass_ips,
        "outboundTag": "direct"
    }));
    let mut bypass_domains = vec![
        "domain:proxy-cheap.com".to_string(),
        "domain:localhost".to_string(),
        "domain:local".to_string(),
        "domain:lan".to_string(),
        "domain:home.arpa".to_string(),
        "domain:ts.net".to_string(),
        "domain:tailscale.com".to_string(),
        "domain:tailscale.io".to_string(),
        "domain:zerotier.com".to_string(),
    ];
    for d in &cfg.local_domains {
        let entry = format!("domain:{d}");
        if !bypass_domains.contains(&entry) {
            bypass_domains.push(entry);
        }
    }
    routing_rules.push(json!({
        "type": "field",
        "domain": bypass_domains,
        "outboundTag": "direct"
    }));

    if g.transparent_enabled && g.tproxy_port > 0 {
        inbounds.push(json!({
            "tag": "tproxy-default",
            "listen": "127.0.0.1",
            "port": g.tproxy_port,
            "protocol": "dokodemo-door",
            "settings": { "network": "tcp,udp", "followRedirect": true },
            "streamSettings": { "sockopt": { "tproxy": "redirect" } },
            "sniffing": {
                "enabled": true,
                "destOverride": ["http", "tls", "quic"],
                "routeOnly": true
            }
        }));
        if g.ipv6_enabled {
            inbounds.push(json!({
                "tag": "tproxy-default-v6",
                "listen": "::1",
                "port": g.tproxy_port,
                "protocol": "dokodemo-door",
                "settings": { "network": "tcp,udp", "followRedirect": true },
                "streamSettings": { "sockopt": { "tproxy": "redirect" } },
                "sniffing": {
                    "enabled": true,
                    "destOverride": ["http", "tls", "quic"],
                    "routeOnly": true
                }
            }));
        }
    }

    if g.local_proxy_enabled {
        let bind = if g.local_proxy_bind.trim().is_empty() {
            "127.0.0.1"
        } else {
            g.local_proxy_bind.trim()
        };
        let use_auth = g.local_proxy_auth_enabled
            && !g.local_proxy_username.trim().is_empty()
            && !g.local_proxy_password.is_empty();
        if g.local_socks_port > 0 {
            let mut settings = json!({
                "auth": if use_auth { "password" } else { "noauth" },
                "udp": true
            });
            if use_auth {
                settings["accounts"] = json!([{
                    "user": g.local_proxy_username.trim(),
                    "pass": g.local_proxy_password
                }]);
            }
            inbounds.push(json!({
                "tag": "local-socks",
                "listen": bind,
                "port": g.local_socks_port,
                "protocol": "socks",
                "settings": settings,
                "sniffing": {
                    "enabled": true,
                    "destOverride": ["http", "tls", "quic"],
                    "routeOnly": true
                }
            }));
        }
        if g.local_http_port > 0 {
            let mut settings = json!({});
            if use_auth {
                settings["accounts"] = json!([{
                    "user": g.local_proxy_username.trim(),
                    "pass": g.local_proxy_password
                }]);
            }
            inbounds.push(json!({
                "tag": "local-http",
                "listen": bind,
                "port": g.local_http_port,
                "protocol": "http",
                "settings": settings,
                "sniffing": {
                    "enabled": true,
                    "destOverride": ["http", "tls", "quic"],
                    "routeOnly": true
                }
            }));
        }
    }

    // Dedicated per-proxy local SOCKS5 ports (1-to-1 pin)
    let mut used_ports: BTreeSet<u16> = [
        api_port,
        g.tproxy_port,
        g.local_socks_port,
        g.local_http_port,
    ]
    .into_iter()
    .collect();
    for node in cfg.proxies.values() {
        if !node.enabled || node.host.trim().is_empty() || node.port == 0 {
            continue;
        }
        if node.local_dedicated_port > 0 && used_ports.insert(node.local_dedicated_port) {
            let tag = format!("dedicated-{}", node.tag);
            let bind = if g.local_proxy_bind.trim().is_empty() {
                "127.0.0.1"
            } else {
                g.local_proxy_bind.trim()
            };
            inbounds.push(json!({
                "tag": tag,
                "listen": bind,
                "port": node.local_dedicated_port,
                "protocol": "socks",
                "settings": { "auth": "noauth", "udp": true }
            }));
            routing_rules.push(json!({
                "type": "field",
                "inboundTag": [tag],
                "outboundTag": outbound_tag(&node.tag)
            }));
        }
    }

    // Source rules sorted by ascending priority
    let mut srules: Vec<&SourceRuleConfig> = cfg
        .source_rules
        .values()
        .filter(|r| r.enabled)
        .collect();
    srules.sort_by_key(|r| (r.priority, r.name.as_str()));

    for rule in srules {
        let srcs = resolve_source_ips(cfg, rule);
        if srcs.is_empty() {
            continue;
        }
        match rule.action.as_str() {
            "block" => {
                routing_rules.push(json!({
                    "type": "field",
                    "source": srcs,
                    "outboundTag": "block"
                }));
            }
            "direct" => {
                routing_rules.push(json!({
                    "type": "field",
                    "source": srcs,
                    "outboundTag": "direct"
                }));
            }
            "proxy" => {
                let route = resolve_proxy_target(
                    &rule.target_proxy_uuid,
                    &g.default_fallback_proxy_uuid,
                    &g.failover_policy,
                    &cfg.proxies,
                    health,
                );
                emit_target_rules(
                    &mut routing_rules,
                    Some(&srcs),
                    None,
                    &[],
                    &[],
                    &route,
                    &cfg.proxies,
                );
            }
            "profile" => {
                if let Some(prof) = cfg.routing_profiles.get(&rule.routing_profile_uuid) {
                    if prof.enabled {
                        let rules = prof.parsed_rules();
                        emit_profile_rules(
                            &mut routing_rules,
                            cfg,
                            health,
                            &rules,
                            Some(&srcs),
                            None,
                            &mut has_cidr_split,
                        );
                        match prof.default_action.as_str() {
                            "direct" => {
                                routing_rules.push(json!({
                                    "type": "field",
                                    "source": srcs,
                                    "outboundTag": "direct"
                                }));
                            }
                            "block" => {
                                routing_rules.push(json!({
                                    "type": "field",
                                    "source": srcs,
                                    "outboundTag": "block"
                                }));
                            }
                            "proxy" if !prof.default_proxy_uuid.is_empty() => {
                                let route = resolve_proxy_target(
                                    &prof.default_proxy_uuid,
                                    &g.default_fallback_proxy_uuid,
                                    &g.failover_policy,
                                    &cfg.proxies,
                                    health,
                                );
                                emit_target_rules(
                                    &mut routing_rules,
                                    Some(&srcs),
                                    None,
                                    &[],
                                    &[],
                                    &route,
                                    &cfg.proxies,
                                );
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Global default Routing Profile rules
    if !g.default_routing_profile_uuid.is_empty() {
        if let Some(prof) = cfg.routing_profiles.get(&g.default_routing_profile_uuid) {
            if prof.enabled {
                let rules = prof.parsed_rules();
                emit_profile_rules(
                    &mut routing_rules,
                    cfg,
                    health,
                    &rules,
                    None,
                    None,
                    &mut has_cidr_split,
                );
            }
        }
    }

    // Global connection default catchall
    let default_route = resolve_proxy_target(
        &g.default_proxy_uuid,
        &g.default_fallback_proxy_uuid,
        &g.failover_policy,
        &cfg.proxies,
        health,
    );
    let mut outbounds = vec![
        json!({
            "tag": "direct",
            "protocol": "freedom",
            "settings": {
                "domainStrategy": match g.ipv6_egress_mode.as_str() {
                    "prefer_ipv4" => "UseIPv4v6",
                    "prefer_ipv6" => "UseIPv6v4",
                    "auto" => "AsIs",
                    _ => "UseIPv4",
                }
            }
        }),
        json!({ "tag": "block", "protocol": "blackhole" }),
    ];
    for node in cfg.proxies.values() {
        if !node.enabled || node.host.trim().is_empty() || node.port == 0 {
            continue;
        }
        outbounds.push(render_xray_proxy_outbound(node));
    }

    if default_route.outbound_tag != "direct" {
        emit_target_rules(
            &mut routing_rules,
            None,
            None,
            &[],
            &[],
            &default_route,
            &cfg.proxies,
        );
    }

    json!({
        "log": { "loglevel": "warning" },
        "stats": {},
        "api": {
            "tag": "api",
            "services": ["StatsService", "HandlerService"]
        },
        "inbounds": inbounds,
        "outbounds": outbounds,
        "routing": {
            "domainStrategy": if has_cidr_split { "IPIfNonMatch" } else { "AsIs" },
            "rules": routing_rules
        }
    })
}

/// Render FreeBSD PF anchor rules for `proxycheap`.
/// Strictly emits ALL translation (`rdr`/`no rdr`) rules BEFORE filter (`pass`/`block`) rules.
pub fn render_pf_anchor(cfg: &PluginConfig) -> String {
    let g = &cfg.general;
    let mut table_entries: BTreeSet<String> = [
        "10.0.0.0/8",
        "172.16.0.0/12",
        "192.168.0.0/16",
        "100.64.0.0/10",
        "127.0.0.0/8",
        "169.254.0.0/16",
        "198.18.0.0/15",
        "224.0.0.0/4",
        "240.0.0.0/4",
        "::1/128",
        "fc00::/7",
        "fd7a:115c:a1e0::/48",
        "fe80::/10",
        "ff00::/8",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    for iface in cfg.interfaces.values() {
        let ip = iface.ipaddr.trim();
        if !ip.is_empty() && is_safe_pf_host_or_cidr(ip) && ip.parse::<std::net::IpAddr>().is_ok() {
            table_entries.insert(ip.to_string());
        }
    }
    for node in cfg.proxies.values() {
        for cand in [node.host.trim(), node.public_ip.trim()] {
            if is_safe_pf_host_or_cidr(cand) && cand.parse::<std::net::IpAddr>().is_ok() {
                table_entries.insert(cand.to_string());
            }
        }
    }
    for host in &cfg.stealthtunnels.exit_hosts {
        if is_safe_pf_host_or_cidr(host) && host.parse::<std::net::IpAddr>().is_ok() {
            table_entries.insert(host.clone());
        }
    }

    let mut rdr_rules: Vec<String> = Vec::new();
    let mut filter_rules: Vec<String> = Vec::new();

    // Per-proxy PF state caps
    for node in cfg.proxies.values() {
        if !node.enabled || node.max_connections == 0 || node.port == 0 {
            continue;
        }
        if !is_safe_pf_host_or_cidr(&node.host) {
            continue;
        }
        let fam = match node.host.trim().parse::<std::net::IpAddr>() {
            Ok(std::net::IpAddr::V6(_)) => "inet6 ",
            Ok(std::net::IpAddr::V4(_)) => "inet ",
            Err(_) => "",
        };
        filter_rules.push(format!(
            "# Proxy '{}' connection cap ({} max states)",
            sanitize_single_line(&node.tag),
            node.max_connections
        ));
        filter_rules.push(format!(
            "pass out quick {fam}proto tcp from any to {} port {} keep state (max {})",
            node.host.trim(),
            node.port,
            node.max_connections
        ));
    }

    if g.enabled && g.transparent_enabled && g.tproxy_port > 0 {
        let mut capture_devs: BTreeSet<String> = BTreeSet::new();
        for key in g
            .capture_interfaces
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let dev = cfg
                .interfaces
                .get(key)
                .map(|i| i.device.as_str())
                .unwrap_or(key);
            if is_safe_pf_iface(dev) && !is_excluded_tunnel_iface(cfg, dev) {
                capture_devs.insert(dev.to_string());
            }
        }

        // Source-specific direct/block exceptions precede interface-wide rdr
        let mut srules: Vec<&SourceRuleConfig> =
            cfg.source_rules.values().filter(|r| r.enabled).collect();
        srules.sort_by_key(|r| (r.priority, r.name.as_str()));

        for dev in &capture_devs {
            if g.dns_bypass_local {
                filter_rules.push(format!(
                    "pass in quick on {dev} proto {{ tcp udp }} from any to ({dev}) port 53 keep state"
                ));
            }
            for rule in &srules {
                let pf_src = match rule.match_type.as_str() {
                    "cidr" if is_safe_pf_host_or_cidr(&rule.source_value) => {
                        Some(rule.source_value.trim().to_string())
                    }
                    "alias" if is_safe_pf_alias(&rule.source_value) => {
                        Some(format!("<{}>", rule.source_value.trim()))
                    }
                    _ => None,
                };
                if let Some(src) = pf_src {
                    if rule.action == "direct" {
                        rdr_rules.push(format!("no rdr on {dev} proto tcp from {src} to any"));
                    } else if rule.action == "block" {
                        filter_rules.push(format!("block drop in quick on {dev} from {src} to any"));
                    }
                }
            }
            rdr_rules.push(format!(
                "rdr pass on {dev} inet proto tcp from any to !<proxycheap_bypass> -> 127.0.0.1 port {}",
                g.tproxy_port
            ));
            if g.ipv6_enabled {
                rdr_rules.push(format!(
                    "rdr pass on {dev} inet6 proto tcp from any to !<proxycheap_bypass> -> ::1 port {}",
                    g.tproxy_port
                ));
            }
            if g.block_quic_udp443 {
                filter_rules.push(format!(
                    "pass in quick on {dev} proto udp from any to (self) port 443 keep state"
                ));
                filter_rules.push(format!(
                    "block drop in quick on {dev} inet proto udp from any to !<proxycheap_bypass> port 443"
                ));
                if g.ipv6_enabled {
                    filter_rules.push(format!(
                        "block drop in quick on {dev} inet6 proto udp from any to !<proxycheap_bypass> port 443"
                    ));
                }
            }
        }
    }

    let mut out = String::from("# Managed by OPNsense Proxy-Cheap (os-proxycheap) — PF Anchor\n");
    out.push_str(&format!(
        "table <proxycheap_bypass> persist {{ {} }}\n",
        table_entries.into_iter().collect::<Vec<_>>().join(", ")
    ));
    if !rdr_rules.is_empty() {
        out.push_str("# Translation rules (must precede filter rules on FreeBSD PF)\n");
        for l in rdr_rules {
            out.push_str(&l);
            out.push('\n');
        }
    }
    if !filter_rules.is_empty() {
        out.push_str("# Filtering rules\n");
        for l in filter_rules {
            out.push_str(&l);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{OpnInterface, RoutingProfileConfig};

    #[test]
    fn pf_anchor_places_rdr_before_filter_and_skips_awg() {
        let mut cfg = PluginConfig::default();
        cfg.general.enabled = true;
        cfg.general.transparent_enabled = true;
        cfg.general.capture_interfaces = "lan,awg_if,ts_if,zt_if".into();
        cfg.general.tproxy_port = 12346;
        cfg.interfaces.insert(
            "lan".into(),
            OpnInterface {
                key: "lan".into(),
                device: "igb1".into(),
                ipaddr: "192.168.1.1".into(),
                subnet: "24".into(),
                descr: "LAN".into(),
            },
        );
        cfg.interfaces.insert(
            "awg_if".into(),
            OpnInterface {
                key: "awg_if".into(),
                device: "awg0".into(),
                ..Default::default()
            },
        );
        cfg.interfaces.insert(
            "ts_if".into(),
            OpnInterface {
                key: "ts_if".into(),
                device: "tailscale0".into(),
                ..Default::default()
            },
        );
        cfg.interfaces.insert(
            "zt_if".into(),
            OpnInterface {
                key: "zt_if".into(),
                device: "ztanv9hnl3srbfe".into(),
                ..Default::default()
            },
        );
        cfg.proxies.insert(
            "p1".into(),
            UpstreamProxyConfig {
                uuid: "p1".into(),
                enabled: true,
                tag: "pc-1".into(),
                host: "45.1.2.3".into(),
                port: 8002,
                max_connections: 50,
                ..Default::default()
            },
        );
        cfg.source_rules.insert(
            "sr1".into(),
            SourceRuleConfig {
                uuid: "sr1".into(),
                enabled: true,
                priority: 10,
                name: "bypass".into(),
                match_type: "alias".into(),
                source_value: "BypassHosts".into(),
                action: "direct".into(),
                ..Default::default()
            },
        );

        let pf = render_pf_anchor(&cfg);
        assert!(pf.contains("45.1.2.3"));
        assert!(pf.contains("198.18.0.0/15"));
        assert!(pf.contains("fd7a:115c:a1e0::/48"));
        assert!(!pf.contains("on awg0"));
        assert!(!pf.contains("on tailscale0"));
        assert!(!pf.contains("on ztanv9hnl3srbfe"));
        let rdr_pos = pf.find("rdr pass on igb1").unwrap();
        let no_rdr_pos = pf.find("no rdr on igb1").unwrap();
        let pass_pos = pf.find("pass out quick").unwrap();
        assert!(no_rdr_pos < rdr_pos);
        assert!(rdr_pos < pass_pos);
    }

    #[test]
    fn pf_anchor_emits_no_rdr_when_transparent_disabled() {
        let mut cfg = PluginConfig::default();
        cfg.general.enabled = true;
        cfg.general.transparent_enabled = false;
        cfg.general.capture_interfaces = "lan".into();
        let pf = render_pf_anchor(&cfg);
        assert!(!pf.contains("rdr pass"));
    }

    #[test]
    fn xray_config_includes_anti_loop_dedicated_port_and_profile_rules() {
        let mut cfg = PluginConfig::default();
        cfg.general.enabled = true;
        cfg.general.transparent_enabled = true;
        cfg.general.local_proxy_enabled = true;
        cfg.general.default_proxy_uuid = "p1".into();
        cfg.proxies.insert(
            "p1".into(),
            UpstreamProxyConfig {
                uuid: "p1".into(),
                enabled: true,
                tag: "pc-1".into(),
                protocol: "socks5".into(),
                host: "45.1.2.3".into(),
                port: 8002,
                username: "u".into(),
                password: "pw".into(),
                local_dedicated_port: 10811,
                ..Default::default()
            },
        );
        cfg.routing_profiles.insert(
            "rp1".into(),
            RoutingProfileConfig {
                uuid: "rp1".into(),
                enabled: true,
                name: "Test".into(),
                rules_json: r#"[{"list":"manual","entries":["example.com"],"action":"direct"}]"#
                    .into(),
                default_action: "use_default".into(),
                ..Default::default()
            },
        );
        cfg.general.default_routing_profile_uuid = "rp1".into();
        cfg.local_domains = vec!["home".into(), "opnsense.starship.nexus".into()];
        let xray = render_xray_config(&cfg, &BTreeMap::new());
        let s = serde_json::to_string(&xray).unwrap();
        assert!(s.contains("\"45.1.2.3/32\""));
        assert!(s.contains("domain:proxy-cheap.com"));
        assert!(s.contains("domain:home"));
        assert!(s.contains("domain:opnsense.starship.nexus"));
        assert!(s.contains("domain:ts.net"));
        assert!(s.contains("domain:tailscale.com"));
        assert!(s.contains("domain:zerotier.com"));
        assert!(s.contains("198.18.0.0/15"));
        assert!(s.contains("\"port\":10811"));
        assert!(s.contains("domain:example.com"));
        assert!(s.contains("\"outboundTag\":\"proxy-pc-1\""));
    }
}
