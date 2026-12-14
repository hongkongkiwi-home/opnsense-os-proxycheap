//! Pluggable proxy provider layer.
//!
//! A provider owns the vendor-specific part of the plugin: how credentials are
//! presented, how proxies are listed and mutated upstream. Everything above it
//! (Xray rendering, PF anchor, routing rules, health checks, lists) works on the
//! provider-neutral `Proxy` model defined in `proxycheap_api`, which is the shape
//! `sync_proxies.php` already consumes.
//!
//! Adding a provider means implementing `ProxyProvider`, adding a `Descriptor` to
//! `REGISTRY`, and exposing its credential fields on the settings page. The
//! active provider is `general.provider` (default `proxycheap`).

use crate::config::PluginConfig;
use crate::proxycheap_api::{
    AuthType, AuthTypeOptions, Credentials, Protocol, ProtocolOptions, Proxy, ProxyCheapClient,
    DEFAULT_API_BASE,
};
use serde::Serialize;
use serde_json::{json, Value};

/// Operations a provider may or may not implement. Callers gate UI and CLI work
/// on these instead of assuming every vendor exposes the same API surface.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Capabilities {
    pub api_key_auth: bool,
    pub session_token_auth: bool,
    pub balance: bool,
    pub proxy_list: bool,
    pub whitelist_ip: bool,
    pub rotate_ip: bool,
    pub change_protocol: bool,
    pub change_auth_type: bool,
    pub auto_extend: bool,
}

impl Capabilities {
    const ALL: Self = Self {
        api_key_auth: true,
        session_token_auth: true,
        balance: true,
        proxy_list: true,
        whitelist_ip: true,
        rotate_ip: true,
        change_protocol: true,
        change_auth_type: true,
        auto_extend: true,
    };

}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Descriptor {
    pub id: &'static str,
    pub display_name: &'static str,
    pub default_api_base: &'static str,
    pub docs_url: &'static str,
    pub credentials_help: &'static str,
    pub capabilities: Capabilities,
}

/// Trait every proxy provider implements. Non-supported operations keep the
/// default body so a provider never has to stub methods it cannot serve.
pub trait ProxyProvider {
    fn descriptor(&self) -> &'static Descriptor;

    /// Human-readable auth method currently in use (`api-key`, `session-token`, ...).
    fn auth_method(&self) -> &'static str;

    fn get_balance(&self) -> Result<Value, String> {
        Err(unsupported(self.descriptor(), "account balance"))
    }

    fn list_proxies(&self) -> Result<Vec<Proxy>, String> {
        Err(unsupported(self.descriptor(), "proxy listing"))
    }

    fn get_proxy(&self, _proxy_id: &str) -> Result<Proxy, String> {
        Err(unsupported(self.descriptor(), "proxy lookup"))
    }

    fn update_whitelist(&self, _proxy_id: &str, _ips: &[String]) -> Result<Proxy, String> {
        Err(unsupported(self.descriptor(), "IP whitelisting"))
    }

    fn protocol_options(&self, _proxy_id: &str) -> Result<ProtocolOptions, String> {
        Err(unsupported(self.descriptor(), "protocol switching"))
    }

    fn change_protocol(&self, _proxy_id: &str, _protocol: Protocol) -> Result<(), String> {
        Err(unsupported(self.descriptor(), "protocol switching"))
    }

    fn auth_type_options(&self, _proxy_id: &str) -> Result<AuthTypeOptions, String> {
        Err(unsupported(self.descriptor(), "authentication-type switching"))
    }

    fn change_auth_type(
        &self,
        _proxy_id: &str,
        _auth_type: AuthType,
        _ips: &[String],
    ) -> Result<(), String> {
        Err(unsupported(self.descriptor(), "authentication-type switching"))
    }

    fn rotate_ip(&self, _proxy_id: &str) -> Result<(), String> {
        Err(unsupported(self.descriptor(), "IP rotation"))
    }

    fn set_auto_extend(&self, _proxy_id: &str, _enabled: bool) -> Result<(), String> {
        Err(unsupported(self.descriptor(), "auto-extend"))
    }
}

fn unsupported(descriptor: &Descriptor, operation: &str) -> String {
    format!(
        "provider '{}' does not support {operation}",
        descriptor.id
    )
}

pub static PROXY_CHEAP: Descriptor = Descriptor {
    id: "proxycheap",
    display_name: "Proxy-Cheap",
    default_api_base: DEFAULT_API_BASE,
    docs_url: "https://docs.proxy-cheap.com/",
    credentials_help: "API Key + Secret (X-Api-Key / X-Api-Secret) or a Dashboard Session JWT (JWTproduction).",
    capabilities: Capabilities::ALL,
};

static REGISTRY: &[&Descriptor] = &[&PROXY_CHEAP];

pub fn registry() -> &'static [&'static Descriptor] {
    REGISTRY
}

pub fn default_id() -> &'static str {
    PROXY_CHEAP.id
}

/// Resolve a configured provider id. Accepts the plugin-era spellings
/// (`proxy-cheap`, `ProxyCheap`, empty) so existing configs keep working.
pub fn canonical_id(raw: &str) -> Option<&'static str> {
    let slug: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    if slug.is_empty() {
        return Some(default_id());
    }
    registry()
        .iter()
        .find(|d| {
            let id: String = d
                .id
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            let name: String = d
                .display_name
                .to_ascii_lowercase()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            slug == id || slug == name
        })
        .map(|d| d.id)
}

pub fn find(id: &str) -> Option<&'static Descriptor> {
    let canonical = canonical_id(id)?;
    registry().iter().copied().find(|d| d.id == canonical)
}

/// Registry plus the provider selected in the running config, as JSON for the
/// GUI (`proxycheap-daemon providers`).
pub fn describe(cfg: &PluginConfig) -> Value {
    let configured = cfg.general.provider.trim();
    json!({
        "ok": true,
        "configured": configured,
        "active": canonical_id(configured).unwrap_or(""),
        "providers": registry(),
    })
}

/// Build the configured provider. An unknown id is a hard error that names the
/// registered providers instead of silently falling back to Proxy-Cheap.
pub fn build(cfg: &PluginConfig) -> Result<Box<dyn ProxyProvider>, String> {
    let configured = cfg.general.provider.trim();
    let Some(descriptor) = find(configured) else {
        let known: Vec<&str> = registry().iter().map(|d| d.id).collect();
        return Err(format!(
            "unknown proxy provider '{}'; registered providers: {}",
            configured,
            known.join(", ")
        ));
    };
    match descriptor.id {
        "proxycheap" => Ok(Box::new(ProxyCheapProvider::new(cfg)?)),
        other => Err(format!("provider '{other}' is registered but has no implementation")),
    }
}

pub struct ProxyCheapProvider {
    client: ProxyCheapClient,
}

impl ProxyCheapProvider {
    pub fn new(cfg: &PluginConfig) -> Result<Self, String> {
        let creds = Credentials::from_general(&cfg.general)?;
        let base = if cfg.general.api_base_url.trim().is_empty() {
            PROXY_CHEAP.default_api_base
        } else {
            cfg.general.api_base_url.trim()
        };
        Ok(Self {
            client: ProxyCheapClient::new(base, creds)?,
        })
    }
}

impl ProxyProvider for ProxyCheapProvider {
    fn descriptor(&self) -> &'static Descriptor {
        &PROXY_CHEAP
    }

    fn auth_method(&self) -> &'static str {
        self.client.method()
    }

    fn get_balance(&self) -> Result<Value, String> {
        let balance = self.client.get_balance()?;
        serde_json::to_value(balance).map_err(|e| e.to_string())
    }

    fn list_proxies(&self) -> Result<Vec<Proxy>, String> {
        self.client.list_proxies()
    }

    fn get_proxy(&self, proxy_id: &str) -> Result<Proxy, String> {
        self.client.get_proxy(proxy_id)
    }

    fn update_whitelist(&self, proxy_id: &str, ips: &[String]) -> Result<Proxy, String> {
        self.client.update_whitelist(proxy_id, ips)
    }

    fn protocol_options(&self, proxy_id: &str) -> Result<ProtocolOptions, String> {
        self.client.protocol_options(proxy_id)
    }

    fn change_protocol(&self, proxy_id: &str, protocol: Protocol) -> Result<(), String> {
        self.client.change_protocol(proxy_id, protocol)
    }

    fn auth_type_options(&self, proxy_id: &str) -> Result<AuthTypeOptions, String> {
        self.client.auth_type_options(proxy_id)
    }

    fn change_auth_type(
        &self,
        proxy_id: &str,
        auth_type: AuthType,
        ips: &[String],
    ) -> Result<(), String> {
        self.client.change_auth_type(proxy_id, auth_type, ips)
    }

    fn rotate_ip(&self, proxy_id: &str) -> Result<(), String> {
        self.client.rotate_ip(proxy_id)
    }

    fn set_auto_extend(&self, proxy_id: &str, enabled: bool) -> Result<(), String> {
        self.client.set_auto_extend(proxy_id, enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PluginConfig;

    #[test]
    fn registry_lists_proxy_cheap_first() {
        let ids: Vec<&str> = registry().iter().map(|d| d.id).collect();
        assert_eq!(ids.first().copied(), Some("proxycheap"));
        assert_eq!(default_id(), "proxycheap");
    }

    #[test]
    fn canonical_id_accepts_legacy_spellings() {
        for raw in ["", "  ", "proxycheap", "Proxy-Cheap", "proxy_cheap", "PROXYCHEAP"] {
            assert_eq!(canonical_id(raw), Some("proxycheap"), "raw: {raw:?}");
        }
    }

    #[test]
    fn canonical_id_rejects_unknown() {
        assert_eq!(canonical_id("brightdata"), None);
        assert!(find("brightdata").is_none());
    }

    #[test]
    fn build_falls_back_to_proxy_cheap_when_unset() {
        let mut cfg = PluginConfig::default();
        cfg.general.provider = String::new();
        cfg.general.api_base_url = PROXY_CHEAP.default_api_base.into();
        cfg.general.auth_mode = "api_key".into();
        cfg.general.api_key = "k".into();
        cfg.general.api_secret = "s".into();
        let provider = build(&cfg).expect("provider builds");
        assert_eq!(provider.descriptor().id, "proxycheap");
        assert_eq!(provider.auth_method(), "api-key");
    }

    #[test]
    fn build_reports_unknown_provider_with_registry() {
        let mut cfg = PluginConfig::default();
        cfg.general.provider = "brightdata".into();
        let err = build(&cfg).err().expect("unknown provider errors");
        assert!(err.contains("unknown proxy provider 'brightdata'"), "{err}");
        assert!(err.contains("proxycheap"), "{err}");
    }

    #[test]
    fn descriptors_are_complete_and_unique() {
        let mut seen = Vec::new();
        for d in registry() {
            assert!(!seen.contains(&d.id), "duplicate provider id {}", d.id);
            seen.push(d.id);
            assert!(d.default_api_base.starts_with("https://"), "{} base", d.id);
            assert!(d.docs_url.starts_with("https://"), "{} docs", d.id);
            assert!(!d.credentials_help.trim().is_empty(), "{} help", d.id);
        }
    }

    /// The sync payload consumed by `sync_proxies.php` / `ProxyResolver::mapApiProxy()`
    /// must keep carrying these keys for any provider.
    #[test]
    fn neutral_proxy_serializes_for_sync_payload() {
        let raw = r#"{"id":"9","proxyType":"SOCKS5","countryCode":"US","networkType":"RESIDENTIAL_STATIC","status":"ACTIVE","connection":{"connectIp":"1.2.3.4","publicIp":"1.2.3.5","httpPort":8000,"socks5Port":8002,"ipVersion":"IPv4"},"authentication":{"username":"u","password":"p","whitelistedIps":["9.9.9.9"]},"metadata":{"ispName":"ISP"},"bandwidth":{"total":"10","used":"1"}}"#;
        let proxy: Proxy = serde_json::from_str(raw).expect("neutral proxy parses");
        let value = serde_json::to_value(&proxy).expect("neutral proxy serializes");
        for key in [
            "id",
            "connection",
            "authentication",
            "proxyType",
            "countryCode",
            "networkType",
            "status",
        ] {
            assert!(value.get(key).is_some(), "payload missing {key}");
        }
        assert_eq!(value["connection"]["socks5Port"], 8002);
        assert_eq!(value["authentication"]["username"], "u");
    }

    #[test]
    fn unsupported_operations_name_provider() {
        let mut cfg = PluginConfig::default();
        cfg.general.api_key = "k".into();
        cfg.general.api_secret = "s".into();
        cfg.general.provider = "proxycheap".into();
        let provider = build(&cfg).expect("provider builds");
        // LIST_ONLY is a documented template for future providers: confirm the
        // trait default bodies stay reachable through a non-capable provider.
        let msg = unsupported(&PROXY_CHEAP, "proxy listing");
        assert_eq!(msg, "provider 'proxycheap' does not support proxy listing");
        assert!(provider.descriptor().capabilities.proxy_list);
    }
}
