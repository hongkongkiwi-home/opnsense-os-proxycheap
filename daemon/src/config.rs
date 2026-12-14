use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginConfig {
    pub general: GeneralConfig,
    pub proxies: BTreeMap<String, UpstreamProxyConfig>,
    pub source_rules: BTreeMap<String, SourceRuleConfig>,
    pub routing_lists: BTreeMap<String, RoutingListConfig>,
    pub routing_profiles: BTreeMap<String, RoutingProfileConfig>,
    /// OPNsense logical interface key (e.g. "lan", "opt1") -> interface metadata
    #[serde(default)]
    pub interfaces: BTreeMap<String, OpnInterface>,
    /// OPNsense firewall alias name -> static entries (IPs/CIDRs/hosts)
    #[serde(default)]
    pub aliases: BTreeMap<String, Vec<String>>,
    /// Coexistence info when os-stealth-tunnels is installed in config.xml
    #[serde(default)]
    pub stealthtunnels: StealthTunnelsInfo,
    /// Local OPNsense domain and WebGUI alternate hostnames for automatic direct bypass
    #[serde(default)]
    pub local_domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OpnInterface {
    pub key: String,
    pub device: String,
    pub ipaddr: String,
    pub subnet: String,
    pub descr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StealthTunnelsInfo {
    pub installed: bool,
    pub awg_interface: String,
    pub listen_ports: Vec<u16>,
    pub exit_hosts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub enabled: bool,
    /// Which pluggable proxy provider serves this account (see `providers`).
    pub provider: String,
    pub auth_mode: String,
    pub api_key: String,
    pub api_secret: String,
    pub session_token: String,
    pub api_base_url: String,
    pub auto_sync_interval_mins: u64,
    pub auto_whitelist_wan: bool,
    pub sync_to_stealthtunnels: bool,
    pub default_proxy_uuid: String,
    pub default_fallback_proxy_uuid: String,
    pub default_routing_profile_uuid: String,
    pub failover_policy: String,
    pub transparent_enabled: bool,
    pub capture_interfaces: String,
    pub tproxy_port: u16,
    pub xray_binary: String,
    pub xray_config_path: String,
    pub xray_api_port: u16,
    pub local_proxy_enabled: bool,
    pub local_proxy_bind: String,
    pub local_socks_port: u16,
    pub local_http_port: u16,
    pub local_proxy_auth_enabled: bool,
    pub local_proxy_username: String,
    pub local_proxy_password: String,
    pub ipv6_enabled: bool,
    pub ipv6_egress_mode: String,
    pub block_quic_udp443: bool,
    pub dns_bypass_local: bool,
    pub healthcheck_enabled: bool,
    pub healthcheck_interval: u64,
    pub lists_auto_sync_enabled: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "proxycheap".into(),
            auth_mode: "api_key".into(),
            api_key: String::new(),
            api_secret: String::new(),
            session_token: String::new(),
            api_base_url: "https://api.proxy-cheap.com".into(),
            auto_sync_interval_mins: 60,
            auto_whitelist_wan: false,
            sync_to_stealthtunnels: false,
            default_proxy_uuid: String::new(),
            default_fallback_proxy_uuid: String::new(),
            default_routing_profile_uuid: String::new(),
            failover_policy: "fallback_then_direct".into(),
            transparent_enabled: false,
            capture_interfaces: String::new(),
            tproxy_port: 12346,
            xray_binary: "/usr/local/bin/xray".into(),
            xray_config_path: "/usr/local/etc/proxycheap/xray.json".into(),
            xray_api_port: 10086,
            local_proxy_enabled: true,
            local_proxy_bind: "127.0.0.1".into(),
            local_socks_port: 10810,
            local_http_port: 18080,
            local_proxy_auth_enabled: false,
            local_proxy_username: String::new(),
            local_proxy_password: String::new(),
            ipv6_enabled: false,
            ipv6_egress_mode: "ipv4_only".into(),
            block_quic_udp443: true,
            dns_bypass_local: true,
            healthcheck_enabled: true,
            healthcheck_interval: 60,
            lists_auto_sync_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpstreamProxyConfig {
    pub uuid: String,
    pub enabled: bool,
    pub source: String, // "proxycheap" | "manual"
    pub proxycheap_id: String,
    pub name: String,
    pub tag: String,
    pub network_type: String,
    pub country_code: String,
    pub isp_name: String,
    pub protocol: String, // "socks5" | "http"
    pub host: String,
    pub public_ip: String,
    pub port: u16,
    pub http_port: u16,
    pub socks5_port: u16,
    pub auth_type: String, // "USERNAME_PASSWORD" | "IP_WHITELIST"
    pub username: String,
    pub password: String,
    pub whitelisted_ips: String,
    pub ip_family: String, // "ipv4_only" | "ipv6_only" | "dual_stack"
    pub udp_enabled: bool,
    pub max_connections: u32,
    pub max_bandwidth_mbps: u32,
    pub overload_action: String,
    pub fallback_proxy_uuid: String,
    pub priority: u32,
    pub health_check_url: String,
    pub expires_at: String,
    pub bandwidth_total: String,
    pub bandwidth_used: String,
    pub status: String,
    pub auto_extend_enabled: bool,
    pub local_dedicated_port: u16,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SourceRuleConfig {
    pub uuid: String,
    pub enabled: bool,
    pub priority: u32,
    pub name: String,
    pub match_type: String, // "interface" | "cidr" | "alias"
    pub source_value: String,
    pub action: String, // "proxy" | "profile" | "direct" | "block"
    pub target_proxy_uuid: String,
    pub routing_profile_uuid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutingListConfig {
    pub uuid: String,
    pub enabled: bool,
    pub name: String,
    pub tag: String,
    pub source_type: String,
    pub source_url: String,
    pub format_parser: String,
    pub refresh_interval_hours: u32,
    pub inline_entries: String,
    pub exclude_entries: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutingRuleSpec {
    #[serde(default)]
    pub list: String,
    #[serde(default)]
    pub entries: Vec<String>,
    #[serde(default)]
    pub action: String, // "proxy" | "exit_node" | "direct" | "block"
    #[serde(default, alias = "exit_node")]
    pub proxy: String,
    #[serde(default)]
    pub failover_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutingProfileConfig {
    pub uuid: String,
    pub enabled: bool,
    pub name: String,
    pub description: String,
    pub rules_json: String,
    pub default_action: String, // "use_default" | "direct" | "proxy" | "block"
    pub default_proxy_uuid: String,
}

impl RoutingProfileConfig {
    pub fn parsed_rules(&self) -> Vec<RoutingRuleSpec> {
        let trimmed = self.rules_json.trim();
        if trimmed.is_empty() {
            return Vec::new();
        }
        serde_json::from_str::<Vec<RoutingRuleSpec>>(trimmed).unwrap_or_default()
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(s.trim(), "1" | "true" | "yes" | "on")
}

fn parse_u16_or(s: &str, def: u16) -> u16 {
    s.trim().parse().unwrap_or(def)
}

fn parse_u32_or(s: &str, def: u32) -> u32 {
    s.trim().parse().unwrap_or(def)
}

fn parse_u64_or(s: &str, def: u64) -> u64 {
    s.trim().parse().unwrap_or(def)
}

pub fn load_from_opnsense_xml<P: AsRef<Path>>(path: P) -> Result<PluginConfig, String> {
    let xml = fs::read_to_string(path.as_ref())
        .map_err(|e| format!("read {}: {e}", path.as_ref().display()))?;
    parse_opnsense_xml(&xml)
}

pub fn parse_opnsense_xml(xml: &str) -> Result<PluginConfig, String> {
    let mut cfg = PluginConfig::default();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut stack: Vec<String> = Vec::new();
    let mut buf = Vec::new();

    let mut cur_proxy_uuid: Option<String> = None;
    let mut cur_proxy = UpstreamProxyConfig::default();
    let mut cur_srule_uuid: Option<String> = None;
    let mut cur_srule = SourceRuleConfig::default();
    let mut cur_rlist_uuid: Option<String> = None;
    let mut cur_rlist = RoutingListConfig::default();
    let mut cur_rprof_uuid: Option<String> = None;
    let mut cur_rprof = RoutingProfileConfig::default();

    let mut cur_iface_key: Option<String> = None;
    let mut cur_iface = OpnInterface::default();
    let mut cur_alias_name = String::new();
    let mut cur_alias_addr = String::new();
    let mut in_alias = false;
    let mut cur_st_host = String::new();

    let mut text_buf = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let mut uuid_attr = String::new();
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref() == b"uuid" {
                        uuid_attr = String::from_utf8_lossy(&attr.value).to_string();
                    }
                }
                text_buf.clear();

                // Detect OPNsense/ProxyCheap array items
                if stack.len() == 5
                    && stack[0] == "opnsense"
                    && stack[1] == "OPNsense"
                    && stack[2] == "ProxyCheap"
                {
                    match (stack[3].as_str(), stack[4].as_str(), name.as_str()) {
                        ("proxies", "proxies", "proxy") => {
                            cur_proxy_uuid = Some(uuid_attr.clone());
                            cur_proxy = UpstreamProxyConfig {
                                uuid: uuid_attr,
                                enabled: true,
                                source: "proxycheap".into(),
                                protocol: "socks5".into(),
                                ip_family: "ipv4_only".into(),
                                udp_enabled: true,
                                overload_action: "failover_next".into(),
                                priority: 100,
                                health_check_url: "https://1.1.1.1/cdn-cgi/trace".into(),
                                ..Default::default()
                            };
                        }
                        ("sourcerules", "rules", "rule") => {
                            cur_srule_uuid = Some(uuid_attr.clone());
                            cur_srule = SourceRuleConfig {
                                uuid: uuid_attr,
                                enabled: true,
                                priority: 100,
                                ..Default::default()
                            };
                        }
                        ("routinglists", "lists", "list") => {
                            cur_rlist_uuid = Some(uuid_attr.clone());
                            cur_rlist = RoutingListConfig {
                                uuid: uuid_attr,
                                enabled: true,
                                source_type: "inline".into(),
                                format_parser: "auto".into(),
                                refresh_interval_hours: 24,
                                ..Default::default()
                            };
                        }
                        ("routingprofiles", "profiles", "profile") => {
                            cur_rprof_uuid = Some(uuid_attr.clone());
                            cur_rprof = RoutingProfileConfig {
                                uuid: uuid_attr,
                                enabled: true,
                                default_action: "use_default".into(),
                                ..Default::default()
                            };
                        }
                        _ => {}
                    }
                }

                // Detect <opnsense><interfaces><lan>
                if stack.len() == 2 && stack[0] == "opnsense" && stack[1] == "interfaces" {
                    cur_iface_key = Some(name.clone());
                    cur_iface = OpnInterface {
                        key: name.clone(),
                        ..Default::default()
                    };
                }

                // Detect <opnsense><OPNsense><Firewall><Alias><aliases><alias>
                if stack.len() == 5
                    && stack[0] == "opnsense"
                    && stack[1] == "OPNsense"
                    && stack[2] == "Firewall"
                    && stack[3] == "Alias"
                    && stack[4] == "aliases"
                    && name == "alias"
                {
                    in_alias = true;
                    cur_alias_name.clear();
                    cur_alias_addr.clear();
                }

                // Detect legacy <opnsense><aliases><alias>
                if stack.len() == 2 && stack[0] == "opnsense" && stack[1] == "aliases" && name == "alias" {
                    in_alias = true;
                    cur_alias_name.clear();
                    cur_alias_addr.clear();
                }

                // Detect os-stealth-tunnels installation
                if stack.len() == 2
                    && stack[0] == "opnsense"
                    && stack[1] == "OPNsense"
                    && name == "StealthTunnels"
                {
                    cfg.stealthtunnels.installed = true;
                }
                if name == "exitnode"
                    && stack.len() >= 4
                    && stack[2] == "StealthTunnels"
                {
                    cur_st_host.clear();
                }

                stack.push(name);
            }
            Ok(Event::Text(e)) => {
                if let Ok(t) = e.unescape() {
                    text_buf.push_str(&t);
                }
            }
            Ok(Event::CData(e)) => {
                text_buf.push_str(&String::from_utf8_lossy(e.as_ref()));
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let val = text_buf.trim().to_string();
                text_buf.clear();
                stack.pop();

                // ProxyCheap/general
                if stack.len() == 4
                    && stack[0] == "opnsense"
                    && stack[1] == "OPNsense"
                    && stack[2] == "ProxyCheap"
                    && stack[3] == "general"
                {
                    apply_general_field(&mut cfg.general, &tag, &val);
                }

                // ProxyCheap/proxies/proxies/proxy/*
                if let Some(ref uuid) = cur_proxy_uuid.clone() {
                    if stack.len() == 6 && stack[5] == "proxy" {
                        apply_proxy_field(&mut cur_proxy, &tag, &val);
                    } else if tag == "proxy" && stack.len() == 5 {
                        cfg.proxies.insert(uuid.clone(), cur_proxy.clone());
                        cur_proxy_uuid = None;
                    }
                }

                // ProxyCheap/sourcerules/rules/rule/*
                if let Some(ref uuid) = cur_srule_uuid.clone() {
                    if stack.len() == 6 && stack[5] == "rule" {
                        apply_srule_field(&mut cur_srule, &tag, &val);
                    } else if tag == "rule" && stack.len() == 5 {
                        cfg.source_rules.insert(uuid.clone(), cur_srule.clone());
                        cur_srule_uuid = None;
                    }
                }

                // ProxyCheap/routinglists/lists/list/*
                if let Some(ref uuid) = cur_rlist_uuid.clone() {
                    if stack.len() == 6 && stack[5] == "list" {
                        apply_rlist_field(&mut cur_rlist, &tag, &val);
                    } else if tag == "list" && stack.len() == 5 {
                        cfg.routing_lists.insert(uuid.clone(), cur_rlist.clone());
                        cur_rlist_uuid = None;
                    }
                }

                // ProxyCheap/routingprofiles/profiles/profile/*
                if let Some(ref uuid) = cur_rprof_uuid.clone() {
                    if stack.len() == 6 && stack[5] == "profile" {
                        apply_rprof_field(&mut cur_rprof, &tag, &val);
                    } else if tag == "profile" && stack.len() == 5 {
                        cfg.routing_profiles.insert(uuid.clone(), cur_rprof.clone());
                        cur_rprof_uuid = None;
                    }
                }

                // <system><domain> and <system><webgui><althostnames>
                if stack.len() == 2 && stack[0] == "opnsense" && stack[1] == "system" && tag == "domain" && !val.is_empty() {
                    push_local_domain(&mut cfg.local_domains, &val);
                }
                if stack.len() == 3
                    && stack[0] == "opnsense"
                    && stack[1] == "system"
                    && stack[2] == "webgui"
                    && tag == "althostnames"
                    && !val.is_empty()
                {
                    for part in val.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
                        push_local_domain(&mut cfg.local_domains, part);
                    }
                }

                // <interfaces>/<key>/*
                if let Some(ref key) = cur_iface_key.clone() {
                    if stack.len() == 3 && &stack[2] == key {
                        match tag.as_str() {
                            "if" => cur_iface.device = val.clone(),
                            "ipaddr" => cur_iface.ipaddr = val.clone(),
                            "subnet" => cur_iface.subnet = val.clone(),
                            "descr" => cur_iface.descr = val.clone(),
                            _ => {}
                        }
                    } else if &tag == key && stack.len() == 2 {
                        if !cur_iface.device.is_empty() {
                            cfg.interfaces.insert(key.clone(), cur_iface.clone());
                        }
                        cur_iface_key = None;
                    }
                }

                // Aliases
                if in_alias {
                    if tag == "name" && cur_alias_name.is_empty() {
                        cur_alias_name = val.clone();
                    } else if (tag == "content" || tag == "address") && !val.is_empty() {
                        cur_alias_addr = val.clone();
                    } else if tag == "alias" {
                        if !cur_alias_name.is_empty() && !cur_alias_addr.is_empty() {
                            let entries: Vec<String> = cur_alias_addr
                                .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            if !entries.is_empty() {
                                cfg.aliases.insert(cur_alias_name.clone(), entries);
                            }
                        }
                        in_alias = false;
                    }
                }

                // StealthTunnels coexistence metadata
                if stack.len() == 4
                    && stack[0] == "opnsense"
                    && stack[1] == "OPNsense"
                    && stack[2] == "StealthTunnels"
                    && stack[3] == "general"
                {
                    match tag.as_str() {
                        "awg_interface" if !val.is_empty() => {
                            cfg.stealthtunnels.awg_interface = val.clone();
                        }
                        "xray_port" | "xray_fallback_port" | "hysteria_port" | "awg_port" => {
                            if let Ok(p) = val.parse::<u16>() {
                                if p > 0 && !cfg.stealthtunnels.listen_ports.contains(&p) {
                                    cfg.stealthtunnels.listen_ports.push(p);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if stack.len() >= 5 && stack[2] == "StealthTunnels" && tag == "host" && !val.is_empty()
                {
                    cur_st_host = val.clone();
                } else if tag == "exitnode"
                    && stack.len() >= 4
                    && stack[2] == "StealthTunnels"
                    && !cur_st_host.is_empty()
                {
                    if !cfg.stealthtunnels.exit_hosts.contains(&cur_st_host) {
                        cfg.stealthtunnels.exit_hosts.push(cur_st_host.clone());
                    }
                    cur_st_host.clear();
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(cfg)
}

fn push_local_domain(out: &mut Vec<String>, raw: &str) {
    let clean = raw
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if clean.is_empty()
        || clean.len() > 253
        || !clean
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return;
    }
    if !out.contains(&clean) {
        out.push(clean);
    }
}

fn apply_general_field(g: &mut GeneralConfig, tag: &str, val: &str) {
    match tag {
        "enabled" => g.enabled = parse_bool(val),
        "provider" if !val.trim().is_empty() => g.provider = val.trim().into(),
        "auth_mode" => g.auth_mode = val.into(),
        "api_key" => g.api_key = val.into(),
        "api_secret" => g.api_secret = val.into(),
        "session_token" => g.session_token = val.into(),
        "api_base_url" if !val.is_empty() => g.api_base_url = val.into(),
        "auto_sync_interval_mins" => g.auto_sync_interval_mins = parse_u64_or(val, 60),
        "auto_whitelist_wan" => g.auto_whitelist_wan = parse_bool(val),
        "sync_to_stealthtunnels" => g.sync_to_stealthtunnels = parse_bool(val),
        "default_proxy_uuid" => g.default_proxy_uuid = val.into(),
        "default_fallback_proxy_uuid" => g.default_fallback_proxy_uuid = val.into(),
        "default_routing_profile_uuid" => g.default_routing_profile_uuid = val.into(),
        "failover_policy" if !val.is_empty() => g.failover_policy = val.into(),
        "transparent_enabled" => g.transparent_enabled = parse_bool(val),
        "capture_interfaces" => g.capture_interfaces = val.into(),
        "tproxy_port" => g.tproxy_port = parse_u16_or(val, 12346),
        "xray_binary" if !val.is_empty() => g.xray_binary = val.into(),
        "xray_config_path" if !val.is_empty() => g.xray_config_path = val.into(),
        "xray_api_port" => g.xray_api_port = parse_u16_or(val, 10086),
        "local_proxy_enabled" => g.local_proxy_enabled = parse_bool(val),
        "local_proxy_bind" if !val.is_empty() => g.local_proxy_bind = val.into(),
        "local_socks_port" => g.local_socks_port = parse_u16_or(val, 1080),
        "local_http_port" => g.local_http_port = parse_u16_or(val, 8080),
        "local_proxy_auth_enabled" => g.local_proxy_auth_enabled = parse_bool(val),
        "local_proxy_username" => g.local_proxy_username = val.into(),
        "local_proxy_password" => g.local_proxy_password = val.into(),
        "ipv6_enabled" => g.ipv6_enabled = parse_bool(val),
        "ipv6_egress_mode" if !val.is_empty() => g.ipv6_egress_mode = val.into(),
        "block_quic_udp443" => g.block_quic_udp443 = parse_bool(val),
        "dns_bypass_local" => g.dns_bypass_local = parse_bool(val),
        "healthcheck_enabled" => g.healthcheck_enabled = parse_bool(val),
        "healthcheck_interval" => g.healthcheck_interval = parse_u64_or(val, 60),
        "lists_auto_sync_enabled" => g.lists_auto_sync_enabled = parse_bool(val),
        _ => {}
    }
}

fn apply_proxy_field(p: &mut UpstreamProxyConfig, tag: &str, val: &str) {
    match tag {
        "enabled" => p.enabled = parse_bool(val),
        "source" if !val.is_empty() => p.source = val.into(),
        "proxycheap_id" => p.proxycheap_id = val.into(),
        "name" => p.name = val.into(),
        "tag" => p.tag = val.into(),
        "network_type" => p.network_type = val.into(),
        "country_code" => p.country_code = val.into(),
        "isp_name" => p.isp_name = val.into(),
        "protocol" if !val.is_empty() => p.protocol = val.to_ascii_lowercase(),
        "host" => p.host = val.into(),
        "public_ip" => p.public_ip = val.into(),
        "port" => p.port = parse_u16_or(val, 0),
        "http_port" => p.http_port = parse_u16_or(val, 0),
        "socks5_port" => p.socks5_port = parse_u16_or(val, 0),
        "auth_type" => p.auth_type = val.into(),
        "username" => p.username = val.into(),
        "password" => p.password = val.into(),
        "whitelisted_ips" => p.whitelisted_ips = val.into(),
        "ip_family" if !val.is_empty() => p.ip_family = val.into(),
        "udp_enabled" => p.udp_enabled = parse_bool(val),
        "max_connections" => p.max_connections = parse_u32_or(val, 0),
        "max_bandwidth_mbps" => p.max_bandwidth_mbps = parse_u32_or(val, 0),
        "overload_action" if !val.is_empty() => p.overload_action = val.into(),
        "fallback_proxy_uuid" => p.fallback_proxy_uuid = val.into(),
        "priority" => p.priority = parse_u32_or(val, 100),
        "health_check_url" => p.health_check_url = val.into(),
        "expires_at" => p.expires_at = val.into(),
        "bandwidth_total" => p.bandwidth_total = val.into(),
        "bandwidth_used" => p.bandwidth_used = val.into(),
        "status" => p.status = val.into(),
        "auto_extend_enabled" => p.auto_extend_enabled = parse_bool(val),
        "local_dedicated_port" => p.local_dedicated_port = parse_u16_or(val, 0),
        "notes" => p.notes = val.into(),
        _ => {}
    }
}

fn apply_srule_field(r: &mut SourceRuleConfig, tag: &str, val: &str) {
    match tag {
        "enabled" => r.enabled = parse_bool(val),
        "priority" => r.priority = parse_u32_or(val, 100),
        "name" => r.name = val.into(),
        "match_type" => r.match_type = val.into(),
        "source_value" => r.source_value = val.into(),
        "action" => r.action = val.into(),
        "target_proxy_uuid" => r.target_proxy_uuid = val.into(),
        "routing_profile_uuid" => r.routing_profile_uuid = val.into(),
        _ => {}
    }
}

fn apply_rlist_field(l: &mut RoutingListConfig, tag: &str, val: &str) {
    match tag {
        "enabled" => l.enabled = parse_bool(val),
        "name" => l.name = val.into(),
        "tag" => l.tag = val.into(),
        "source_type" => l.source_type = val.into(),
        "source_url" => l.source_url = val.into(),
        "format_parser" => l.format_parser = val.into(),
        "refresh_interval_hours" => l.refresh_interval_hours = parse_u32_or(val, 24),
        "inline_entries" => l.inline_entries = val.into(),
        "exclude_entries" => l.exclude_entries = val.into(),
        "notes" => l.notes = val.into(),
        _ => {}
    }
}

fn apply_rprof_field(p: &mut RoutingProfileConfig, tag: &str, val: &str) {
    match tag {
        "enabled" => p.enabled = parse_bool(val),
        "name" => p.name = val.into(),
        "description" => p.description = val.into(),
        "rules_json" => p.rules_json = val.into(),
        "default_action" if !val.is_empty() => p.default_action = val.into(),
        "default_proxy_uuid" => p.default_proxy_uuid = val.into(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_provider_with_proxycheap_default() {
        let absent = parse_opnsense_xml(
            "<opnsense><OPNsense><ProxyCheap><general><enabled>1</enabled></general></ProxyCheap></OPNsense></opnsense>",
        )
        .unwrap();
        assert_eq!(absent.general.provider, "proxycheap");

        let set = parse_opnsense_xml(
            "<opnsense><OPNsense><ProxyCheap><general><provider>brightdata</provider></general></ProxyCheap></OPNsense></opnsense>",
        )
        .unwrap();
        assert_eq!(set.general.provider, "brightdata");

        let blank = parse_opnsense_xml(
            "<opnsense><OPNsense><ProxyCheap><general><provider>  </provider></general></ProxyCheap></OPNsense></opnsense>",
        )
        .unwrap();
        assert_eq!(blank.general.provider, "proxycheap");
    }

    #[test]
    fn parses_proxycheap_interfaces_aliases_and_stealthtunnels() {
        let xml = r#"
        <opnsense>
          <system>
            <domain>home</domain>
            <webgui>
              <althostnames>opnsense.starship.nexus portal.starship.nexus</althostnames>
            </webgui>
          </system>
          <interfaces>
            <lan><if>igb1</if><ipaddr>192.168.1.1</ipaddr><subnet>24</subnet><descr>LAN</descr></lan>
            <opt1><if>vlan20</if><ipaddr>10.20.0.1</ipaddr><subnet>24</subnet><descr>IOT</descr></opt1>
          </interfaces>
          <OPNsense>
            <Firewall>
              <Alias>
                <aliases>
                  <alias uuid="a1"><name>ProxyHosts</name><content>192.168.1.10
192.168.1.20</content></alias>
                </aliases>
              </Alias>
            </Firewall>
            <StealthTunnels>
              <general>
                <awg_interface>awg0</awg_interface>
                <xray_port>443</xray_port>
                <hysteria_port>8443</hysteria_port>
              </general>
              <exitnodes><exitnodes><exitnode uuid="e1"><host>5.6.7.8</host></exitnode></exitnodes></exitnodes>
            </StealthTunnels>
            <ProxyCheap>
              <general>
                <enabled>1</enabled>
                <api_key>ak</api_key>
                <api_secret>as</api_secret>
                <transparent_enabled>1</transparent_enabled>
                <capture_interfaces>lan,opt1</capture_interfaces>
                <sync_to_stealthtunnels>1</sync_to_stealthtunnels>
                <default_proxy_uuid>p1</default_proxy_uuid>
              </general>
              <proxies><proxies>
                <proxy uuid="p1">
                  <enabled>1</enabled>
                  <proxycheap_id>999</proxycheap_id>
                  <name>US ISP</name>
                  <tag>pc-999</tag>
                  <protocol>socks5</protocol>
                  <host>1.2.3.4</host>
                  <port>8002</port>
                </proxy>
              </proxies></proxies>
              <sourcerules><rules>
                <rule uuid="sr1">
                  <enabled>1</enabled>
                  <priority>10</priority>
                  <name>ProxyHosts rule</name>
                  <match_type>alias</match_type>
                  <source_value>ProxyHosts</source_value>
                  <action>proxy</action>
                  <target_proxy_uuid>p1</target_proxy_uuid>
                </rule>
              </rules></sourcerules>
            </ProxyCheap>
          </OPNsense>
        </opnsense>
        "#;
        let cfg = parse_opnsense_xml(xml).unwrap();
        assert!(cfg.general.enabled);
        assert!(cfg.general.sync_to_stealthtunnels);
        assert_eq!(cfg.interfaces["lan"].device, "igb1");
        assert_eq!(cfg.aliases["ProxyHosts"], vec!["192.168.1.10", "192.168.1.20"]);
        assert!(cfg.stealthtunnels.installed);
        assert_eq!(cfg.stealthtunnels.awg_interface, "awg0");
        assert!(cfg.stealthtunnels.listen_ports.contains(&8443));
        assert_eq!(cfg.proxies["p1"].host, "1.2.3.4");
        assert_eq!(cfg.source_rules["sr1"].source_value, "ProxyHosts");
        assert_eq!(
            cfg.local_domains,
            vec!["home", "opnsense.starship.nexus", "portal.starship.nexus"]
        );
    }
}
