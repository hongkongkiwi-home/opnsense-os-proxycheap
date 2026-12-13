use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_API_BASE: &str = "https://api.proxy-cheap.com";

mod flexible {
    use serde::de::{self, Deserializer, Visitor};
    use std::fmt;

    struct F64Visitor;
    impl<'de> Visitor<'de> for F64Visitor {
        type Value = f64;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a number or numeric string")
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<f64, E> {
            Ok(v)
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<f64, E> {
            Ok(v as f64)
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<f64, E> {
            Ok(v as f64)
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<f64, E> {
            v.trim().parse().map_err(E::custom)
        }
        fn visit_string<E: de::Error>(self, v: String) -> Result<f64, E> {
            self.visit_str(&v)
        }
    }

    struct OptF64Visitor;
    impl<'de> Visitor<'de> for OptF64Visitor {
        type Value = Option<f64>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a number, numeric string, or null")
        }
        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(F64Visitor).map(Some)
        }
    }

    pub fn opt_f64<'de, D: Deserializer<'de>>(d: D) -> Result<Option<f64>, D::Error> {
        d.deserialize_option(OptF64Visitor)
    }

    struct U32Visitor;
    impl<'de> Visitor<'de> for U32Visitor {
        type Value = u32;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a non-negative integer or numeric string")
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<u32, E> {
            u32::try_from(v).map_err(|_| E::custom("integer out of range"))
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<u32, E> {
            u32::try_from(v).map_err(|_| E::custom("integer out of range"))
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<u32, E> {
            if v.fract() == 0.0 && v >= 0.0 {
                self.visit_u64(v as u64)
            } else {
                Err(E::custom("expected a whole number"))
            }
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<u32, E> {
            v.trim().parse().map_err(E::custom)
        }
    }

    struct OptU32Visitor;
    impl<'de> Visitor<'de> for OptU32Visitor {
        type Value = Option<u32>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a non-negative integer, numeric string, or null")
        }
        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(U32Visitor).map(Some)
        }
    }

    pub fn opt_u32<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
        d.deserialize_option(OptU32Visitor)
    }

    struct IdVisitor;
    impl<'de> Visitor<'de> for IdVisitor {
        type Value = String;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a string or numeric identifier")
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_string<E: de::Error>(self, v: String) -> Result<String, E> {
            Ok(v)
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<String, E> {
            Ok(v.to_string())
        }
    }

    pub fn id<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        d.deserialize_any(IdVisitor)
    }

    struct OptStringVisitor;
    impl<'de> Visitor<'de> for OptStringVisitor {
        type Value = Option<String>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a string, scalar, or null")
        }
        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(StringVisitor).map(Some)
        }
    }

    struct StringVisitor;
    impl<'de> Visitor<'de> for StringVisitor {
        type Value = String;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a string or scalar")
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_string<E: de::Error>(self, v: String) -> Result<String, E> {
            Ok(v)
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<String, E> {
            Ok(v.to_string())
        }
        fn visit_bool<E: de::Error>(self, v: bool) -> Result<String, E> {
            Ok(v.to_string())
        }
    }

    pub fn opt_string<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
        d.deserialize_option(OptStringVisitor)
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ProxyList {
    Array(Vec<Proxy>),
    Wrapped { proxies: Vec<Proxy> },
}

impl ProxyList {
    fn into_vec(self) -> Vec<Proxy> {
        match self {
            Self::Array(p) | Self::Wrapped { proxies: p } => p,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proxy {
    #[serde(deserialize_with = "flexible::id")]
    pub id: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub network_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authentication: Option<Authentication>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<Connection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_type: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_string"
    )]
    pub created_at: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_string"
    )]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ProxyMetadata>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_extend_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bandwidth: Option<Bandwidth>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Authentication {
    #[serde(default)]
    pub whitelisted_ips: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connect_ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_version: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_u32"
    )]
    pub http_port: Option<u32>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_u32"
    )]
    pub https_port: Option<u32>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_u32"
    )]
    pub socks5_port: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyMetadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isp_name: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bandwidth {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_f64"
    )]
    pub total: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_f64"
    )]
    pub used: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Balance {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "flexible::opt_f64"
    )]
    pub balance: Option<f64>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protocol {
    #[serde(rename = "HTTP")]
    Http,
    #[serde(rename = "SOCKS5")]
    Socks5,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http => f.write_str("HTTP"),
            Self::Socks5 => f.write_str("SOCKS5"),
        }
    }
}

impl FromStr for Protocol {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_uppercase().as_str() {
            "HTTP" | "HTTPS" => Ok(Self::Http),
            "SOCKS5" | "SOCKS" => Ok(Self::Socks5),
            other => Err(format!("invalid protocol '{other}': expected HTTP or SOCKS5")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthType {
    #[serde(rename = "USERNAME_PASSWORD")]
    UsernamePassword,
    #[serde(rename = "IP_WHITELIST")]
    IpWhitelist,
}

impl fmt::Display for AuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UsernamePassword => f.write_str("USERNAME_PASSWORD"),
            Self::IpWhitelist => f.write_str("IP_WHITELIST"),
        }
    }
}

impl FromStr for AuthType {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_uppercase().replace('-', "_").as_str() {
            "USERNAME_PASSWORD" | "USERNAME" | "PASSWORD" => Ok(Self::UsernamePassword),
            "IP_WHITELIST" | "WHITELIST" | "IP" => Ok(Self::IpWhitelist),
            other => Err(format!(
                "invalid auth type '{other}': expected USERNAME_PASSWORD or IP_WHITELIST"
            )),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolOptions {
    #[serde(default)]
    pub current_type: String,
    #[serde(default)]
    pub available_types: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthTypeOptions {
    #[serde(default)]
    pub current_authentication_type: String,
    #[serde(default)]
    pub available_authentication_types: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Credentials {
    ApiKey { key: String, secret: String },
    Bearer(String),
}

/// Normalize a pasted session token: strip surrounding quotes and extract a
/// 3-segment base64url JWT from Cookie headers, `JWTproduction=...`, or
/// `Authorization: Bearer ...` / `Bearer ...` strings.
pub fn normalize_session_token(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    for key in ["jwtproduction=", "jwtstaging=", "jwtlocal="] {
        if let Some(pos) = lower.find(key) {
            let val = &trimmed[pos + key.len()..];
            let end = val.find(|c: char| c == ';' || c.is_whitespace() || c == '"' || c == '\'').unwrap_or(val.len());
            let candidate = val[..end].trim();
            if is_jwt_shape(candidate) {
                return candidate.to_string();
            }
        }
    }
    let stripped = if let Some(rest) = lower.strip_prefix("authorization:") {
        trimmed[trimmed.len() - rest.len()..].trim()
    } else {
        trimmed
    };
    let stripped_lower = stripped.to_ascii_lowercase();
    let candidate = if let Some(rest) = stripped_lower.strip_prefix("bearer ") {
        stripped[stripped.len() - rest.len()..].trim().trim_matches(|c| c == '"' || c == '\'')
    } else {
        stripped
    };
    if is_jwt_shape(candidate) {
        return candidate.to_string();
    }
    trimmed.to_string()
}

fn is_jwt_shape(s: &str) -> bool {
    let mut parts = s.split('.');
    let (Some(a), Some(b), Some(c), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !a.is_empty()
        && !b.is_empty()
        && !c.is_empty()
        && [a, b, c]
            .iter()
            .all(|p| p.bytes().all(|ch| ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'_'))
}

impl Credentials {
    pub fn from_general(g: &crate::config::GeneralConfig) -> Result<Self, String> {
        let key = g.api_key.trim();
        let secret = g.api_secret.trim();
        let tok = normalize_session_token(&g.session_token);
        if g.auth_mode.trim().eq_ignore_ascii_case("session_token") && !tok.is_empty() {
            return Ok(Self::Bearer(tok));
        }
        if !key.is_empty() && !secret.is_empty() {
            return Ok(Self::ApiKey {
                key: key.to_string(),
                secret: secret.to_string(),
            });
        }
        if !tok.is_empty() {
            return Ok(Self::Bearer(tok));
        }
        Err("Missing Proxy-Cheap credentials: configure API Key + Secret or a Dashboard Session JWT.".into())
    }

    pub fn method(&self) -> &'static str {
        match self {
            Self::ApiKey { .. } => "api-key",
            Self::Bearer(_) => "session-token",
        }
    }
}

/// Decode the `exp` claim from a JWT without verifying its signature.
pub fn jwt_expiry(token: &str) -> Option<i64> {
    let payload = token.split('.').nth(1)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    value.get("exp").and_then(Value::as_i64)
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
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

fn encode_segment(segment: &str) -> String {
    let mut encoded = String::with_capacity(segment.len());
    for b in segment.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(b as char)
            }
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}

fn parse_http_status(headers: &str) -> u16 {
    let mut status = 0u16;
    for line in headers.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("HTTP/") {
            if let Some(code_str) = rest.split_whitespace().nth(1) {
                if let Ok(code) = code_str.parse::<u16>() {
                    status = code;
                }
            }
        }
    }
    status
}

fn describe_json_error(value: &Value) -> String {
    if let Some(msg) = value.get("message").and_then(Value::as_str) {
        return msg.to_string();
    }
    if let Some(err) = value.get("error").and_then(Value::as_str) {
        return err.to_string();
    }
    if let Some(errs) = value.get("errors") {
        return errs.to_string();
    }
    value.to_string().chars().take(400).collect()
}

pub fn check_api_response(status: u16, body: &[u8]) -> Result<Vec<u8>, String> {
    if (300..400).contains(&status) {
        return Err(format!(
            "HTTP {status}: authentication failed (API redirected to login page); verify API key/secret or refresh session JWT."
        ));
    }
    let parsed = serde_json::from_slice::<Value>(body).ok();
    if !(200..300).contains(&status) {
        if let Some(val) = parsed {
            return Err(format!("HTTP {status}: {}", describe_json_error(&val)));
        }
        let text = String::from_utf8_lossy(body);
        let trimmed = text.trim();
        if trimmed.starts_with('<') {
            return Err(format!(
                "HTTP {status}: API returned an HTML page instead of JSON (credentials rejected or Cloudflare challenge)."
            ));
        }
        let snippet: String = trimmed.chars().take(400).collect();
        return Err(format!("HTTP {status}: {snippet}"));
    }
    if let Some(ref val) = parsed {
        if val.get("errors").is_some_and(|e| !e.is_null()) {
            return Err(format!("HTTP {status}: {}", describe_json_error(val)));
        }
    } else if !body.is_empty() {
        let text = String::from_utf8_lossy(body);
        if text.trim().starts_with('<') {
            return Err(
                "API returned an HTML page instead of JSON; credentials may be expired or rejected."
                    .into(),
            );
        }
    }
    Ok(body.to_vec())
}

pub fn parse_json<T: DeserializeOwned>(status: u16, body: &[u8]) -> Result<T, String> {
    let ok_body = check_api_response(status, body)?;
    if ok_body.is_empty() {
        return Err(format!("HTTP {status}: API returned an empty body"));
    }
    serde_json::from_slice(&ok_body)
        .map_err(|e| format!("HTTP {status}: failed to parse Proxy-Cheap JSON response: {e}"))
}

#[derive(Debug, Clone)]
pub struct ProxyCheapClient {
    base_url: String,
    credentials: Credentials,
    timeout_secs: u64,
}

impl ProxyCheapClient {
    pub fn new(base_url: &str, credentials: Credentials) -> Result<Self, String> {
        let trimmed = base_url.trim().trim_end_matches('/');
        let base = if trimmed.is_empty() {
            DEFAULT_API_BASE.to_string()
        } else {
            trimmed.to_string()
        };
        if !base.starts_with("https://") && !base.starts_with("http://") {
            return Err(format!("invalid Proxy-Cheap API base URL '{base}'"));
        }
        Ok(Self {
            base_url: base,
            credentials,
            timeout_secs: 30,
        })
    }

    pub fn method(&self) -> &'static str {
        self.credentials.method()
    }

    fn send(&self, method: &str, path: &str, body: Option<&[u8]>) -> Result<(u16, Vec<u8>), String> {
        let url = format!("{}{}", self.base_url, path);
        let hdr_file = crate::create_private_temp_file("pc-hdr", ".txt", b"", 0o600)?;
        let hdr_path = hdr_file.to_string_lossy().to_string();

        let body_file = if let Some(b) = body {
            Some(crate::create_private_temp_file("pc-body", ".json", b, 0o600)?)
        } else {
            None
        };

        let mut cfg = String::new();
        cfg.push_str(&format!("url = \"{}\"\n", curl_escape(&url)));
        cfg.push_str("header = \"Accept: application/json\"\n");
        match &self.credentials {
            Credentials::ApiKey { key, secret } => {
                cfg.push_str(&format!("header = \"X-Api-Key: {}\"\n", curl_escape(key)));
                cfg.push_str(&format!(
                    "header = \"X-Api-Secret: {}\"\n",
                    curl_escape(secret)
                ));
            }
            Credentials::Bearer(token) => {
                cfg.push_str(&format!(
                    "header = \"Authorization: Bearer {}\"\n",
                    curl_escape(token)
                ));
            }
        }
        if body_file.is_some() {
            cfg.push_str("header = \"Content-Type: application/json\"\n");
        }

        let mut cmd = Command::new("curl");
        cmd.args([
            "-sS",
            "--max-time",
            &self.timeout_secs.to_string(),
            "--max-redirs",
            "0",
            "-X",
            method,
            "-D",
            &hdr_path,
            "-K",
            "-",
        ]);
        if let Some(ref bf) = body_file {
            cmd.args(["--data-binary", &format!("@{}", bf.display())]);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                let _ = fs::remove_file(&hdr_file);
                if let Some(ref bf) = body_file {
                    let _ = fs::remove_file(bf);
                }
                format!("failed to invoke curl: {e}")
            })?;

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(cfg.as_bytes());
        }
        let output = child.wait_with_output().map_err(|e| {
            let _ = fs::remove_file(&hdr_file);
            if let Some(ref bf) = body_file {
                let _ = fs::remove_file(bf);
            }
            format!("curl wait error: {e}")
        })?;

        let headers = fs::read_to_string(&hdr_file).unwrap_or_default();
        let _ = fs::remove_file(&hdr_file);
        if let Some(ref bf) = body_file {
            let _ = fs::remove_file(bf);
        }

        let status = parse_http_status(&headers);
        if !output.status.success() && status == 0 {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("network error calling Proxy-Cheap API: {err}"));
        }
        Ok((status, output.stdout))
    }

    pub fn get_balance(&self) -> Result<Balance, String> {
        let (status, body) = self.send("GET", "/account/balance", None)?;
        parse_json(status, &body)
    }

    pub fn list_proxies(&self) -> Result<Vec<Proxy>, String> {
        let (status, body) = self.send("GET", "/proxies", None)?;
        let list: ProxyList = parse_json(status, &body)?;
        Ok(list.into_vec())
    }

    pub fn get_proxy(&self, proxy_id: &str) -> Result<Proxy, String> {
        let path = format!("/proxies/{}", encode_segment(proxy_id));
        let (status, body) = self.send("GET", &path, None)?;
        parse_json(status, &body)
    }

    pub fn update_whitelist(&self, proxy_id: &str, ips: &[String]) -> Result<Proxy, String> {
        let path = format!("/proxies/{}/whitelist-ip", encode_segment(proxy_id));
        let payload = serde_json::to_vec(&serde_json::json!({ "ips": ips }))
            .map_err(|e| e.to_string())?;
        let (status, body) = self.send("POST", &path, Some(&payload))?;
        parse_json(status, &body)
    }

    pub fn protocol_options(&self, proxy_id: &str) -> Result<ProtocolOptions, String> {
        let path = format!("/proxies/{}/change-protocol", encode_segment(proxy_id));
        let (status, body) = self.send("GET", &path, None)?;
        parse_json(status, &body)
    }

    pub fn change_protocol(&self, proxy_id: &str, protocol: Protocol) -> Result<(), String> {
        let path = format!("/proxies/{}/change-protocol", encode_segment(proxy_id));
        let payload = serde_json::to_vec(&serde_json::json!({ "newType": protocol }))
            .map_err(|e| e.to_string())?;
        let (status, body) = self.send("POST", &path, Some(&payload))?;
        let _ = check_api_response(status, &body)?;
        Ok(())
    }

    pub fn auth_type_options(&self, proxy_id: &str) -> Result<AuthTypeOptions, String> {
        let path = format!(
            "/proxies/{}/change-authentication-type",
            encode_segment(proxy_id)
        );
        let (status, body) = self.send("GET", &path, None)?;
        parse_json(status, &body)
    }

    pub fn change_auth_type(
        &self,
        proxy_id: &str,
        auth_type: AuthType,
        ips: &[String],
    ) -> Result<(), String> {
        let path = format!(
            "/proxies/{}/change-authentication-type",
            encode_segment(proxy_id)
        );
        let payload = serde_json::to_vec(&serde_json::json!({
            "newAuthType": auth_type,
            "ips": ips,
        }))
        .map_err(|e| e.to_string())?;
        let (status, body) = self.send("POST", &path, Some(&payload))?;
        let _ = check_api_response(status, &body)?;
        Ok(())
    }

    pub fn rotate_ip(&self, proxy_id: &str) -> Result<(), String> {
        let path = format!("/proxies/{}/rotate-ip", encode_segment(proxy_id));
        let (status, body) = self.send("POST", &path, Some(b"{}"))?;
        let _ = check_api_response(status, &body)?;
        Ok(())
    }

    pub fn set_auto_extend(&self, proxy_id: &str, enabled: bool) -> Result<(), String> {
        let action = if enabled { "enable" } else { "disable" };
        let path = format!(
            "/proxies/{}/auto-extend/{}",
            encode_segment(proxy_id),
            action
        );
        let (status, body) = self.send("POST", &path, Some(b"{}"))?;
        let _ = check_api_response(status, &body)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wrapped_and_bare_proxy_lists() {
        let bare = r#"[{"id":123,"status":"ACTIVE","networkType":"RESIDENTIAL_STATIC","connection":{"connectIp":"1.2.3.4","socks5Port":"8002","httpPort":8000}}]"#;
        let list: ProxyList = serde_json::from_str(bare).unwrap();
        let v = list.into_vec();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].id, "123");
        assert_eq!(v[0].connection.as_ref().unwrap().socks5_port, Some(8002));

        let wrapped = r#"{"proxies":[{"id":"456","status":"ACTIVE","bandwidth":{"total":"10.5","used":2}}]}"#;
        let list2: ProxyList = serde_json::from_str(wrapped).unwrap();
        let v2 = list2.into_vec();
        assert_eq!(v2.len(), 1);
        assert_eq!(v2[0].id, "456");
        assert_eq!(v2[0].bandwidth.as_ref().unwrap().total, Some(10.5));
        assert_eq!(v2[0].bandwidth.as_ref().unwrap().used, Some(2.0));
    }

    #[test]
    fn parses_string_balance() {
        let b: Balance = serde_json::from_str(r#"{"balance":"42.75"}"#).unwrap();
        assert_eq!(b.balance, Some(42.75));
    }

    #[test]
    fn rejects_redirect_html_and_200_errors() {
        assert!(check_api_response(302, b"redirect").unwrap_err().contains("redirected"));
        assert!(check_api_response(401, b"<html>login</html>").unwrap_err().contains("HTML"));
        assert!(check_api_response(200, br#"{"errors":{"coupon":["invalid"]}}"#).is_err());
        assert!(check_api_response(200, br#"{"balance":10}"#).is_ok());
    }

    #[test]
    fn decodes_jwt_expiry() {
        let payload = URL_SAFE_NO_PAD.encode(r#"{"exp":1893456000}"#);
        let tok = format!("hdr.{payload}.sig");
        assert_eq!(jwt_expiry(&tok), Some(1_893_456_000));
        assert_eq!(jwt_expiry("bad"), None);
    }

    #[test]
    fn api_key_takes_precedence_over_session_token() {
        let mut g = crate::config::GeneralConfig::default();
        g.session_token = "jwt".into();
        assert_eq!(Credentials::from_general(&g).unwrap().method(), "session-token");
        g.api_key = "k".into();
        g.api_secret = "s".into();
        assert_eq!(Credentials::from_general(&g).unwrap().method(), "api-key");
    }

    #[test]
    fn normalizes_session_token_variants() {
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJleHAiOjE4OTM0NTYwMDB9.sig_123-abc";
        assert_eq!(normalize_session_token(jwt), jwt);
        assert_eq!(normalize_session_token(&format!("  \"{jwt}\"  ")), jwt);
        assert_eq!(normalize_session_token(&format!("Bearer {jwt}")), jwt);
        assert_eq!(normalize_session_token(&format!("Authorization: Bearer {jwt}")), jwt);
        assert_eq!(normalize_session_token(&format!("JWTproduction={jwt}")), jwt);
        assert_eq!(
            normalize_session_token(&format!("Cookie: foo=1; JWTproduction={jwt}; bar=2")),
            jwt
        );
    }

    #[test]
    fn respects_session_token_auth_mode_when_both_configured() {
        let mut g = crate::config::GeneralConfig::default();
        g.auth_mode = "session_token".into();
        g.api_key = "k".into();
        g.api_secret = "s".into();
        g.session_token = "Bearer eyJ.eyJleHAiOjF9.sig".into();
        assert_eq!(Credentials::from_general(&g).unwrap().method(), "session-token");
        assert!(matches!(
            Credentials::from_general(&g).unwrap(),
            Credentials::Bearer(t) if t == "eyJ.eyJleHAiOjF9.sig"
        ));
    }

    #[test]
    fn parses_protocols_and_auth_types() {
        assert_eq!("socks5".parse::<Protocol>().unwrap(), Protocol::Socks5);
        assert_eq!("https".parse::<Protocol>().unwrap(), Protocol::Http);
        assert_eq!(
            "ip-whitelist".parse::<AuthType>().unwrap(),
            AuthType::IpWhitelist
        );
    }
}
