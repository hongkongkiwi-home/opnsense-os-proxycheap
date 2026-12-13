use crate::config::{PluginConfig, RoutingListConfig};
use crate::lists::{is_valid_slug, parse_inline_entries, DEFAULT_LISTS_DIR};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_LISTS_META: &str = "/var/db/proxycheap/lists_meta.json";
const CATALOG_JSON: &str = include_str!("../../lists/catalog.json");
const MAX_ENTRIES: usize = 200_000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncMetaEntry {
    #[serde(default)]
    pub last_sync_ts: u64,
    #[serde(default)]
    pub entry_count: usize,
    #[serde(default)]
    pub last_error: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub list_ref: String,
    pub ok: bool,
    pub entry_count: usize,
    pub error: String,
}

#[derive(Debug, Deserialize)]
struct CatalogSource {
    url: String,
    #[serde(default = "default_plain")]
    parser: String,
}

fn default_plain() -> String {
    "plain".to_string()
}

#[derive(Debug, Deserialize)]
struct CatalogList {
    id: String,
    category: String,
    #[serde(default)]
    include: Vec<String>,
    #[serde(default)]
    sources: Vec<CatalogSource>,
    #[serde(default)]
    fallback_sources: Vec<CatalogSource>,
    #[serde(default)]
    builtin: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CatalogDoc {
    #[serde(default)]
    lists: Vec<CatalogList>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn load_sync_meta(path: &str) -> BTreeMap<String, SyncMetaEntry> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_sync_meta(path: &str, meta: &BTreeMap<String, SyncMetaEntry>) -> Result<(), String> {
    let json = serde_json::to_string_pretty(meta).map_err(|e| e.to_string())?;
    crate::write_atomic(path, &json, 0o600)
}

fn fetch_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err(format!("unsupported list URL scheme: {trimmed}"));
    }
    let out = Command::new("curl")
        .args([
            "-sS",
            "-f",
            "-L",
            "--max-time",
            "25",
            "--max-filesize",
            "10485760",
            trimmed,
        ])
        .output()
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("HTTP fetch failed for {trimmed}")
        } else {
            err
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Normalize entries from plain, clash/mihomo YAML, sing-box JSON, surge/qx/loon,
/// or adblock/hosts feeds into deduplicated CIDR/domain lines.
pub fn parse_feed_entries(raw: &str, parser: &str) -> Vec<String> {
    let p = parser.trim().to_ascii_lowercase();
    let effective = if p.is_empty() || p == "auto" {
        let head = raw.trim_start();
        if head.starts_with('{') {
            "singbox"
        } else if raw.contains("payload:") {
            "clash"
        } else if raw.contains("DOMAIN-SUFFIX,") || raw.contains("IP-CIDR,") || raw.contains("HOST-SUFFIX,") {
            "surge_qx"
        } else if raw.contains("||") && raw.contains('^') {
            "adblock_hosts"
        } else {
            "plain"
        }
    } else {
        p.as_str()
    };

    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push = |item: String| {
        if out.len() >= MAX_ENTRIES {
            return;
        }
        let s = item.trim().trim_matches('\'').trim_matches('"').trim().to_string();
        if s.is_empty() || s.starts_with('#') || s.starts_with('!') || s.starts_with("//") {
            return;
        }
        if seen.insert(s.clone()) {
            out.push(s);
        }
    };

    match effective {
        "singbox" | "ip_json" => {
            if let Ok(val) = serde_json::from_str::<Value>(raw) {
                if let Some(rules) = val.get("rules").and_then(Value::as_array) {
                    for r in rules {
                        for key in ["domain", "domain_suffix", "ip_cidr"] {
                            if let Some(arr) = r.get(key).and_then(Value::as_array) {
                                for v in arr {
                                    if let Some(s) = v.as_str() {
                                        push(s.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(prefixes) = val.get("prefixes").and_then(Value::as_array) {
                    for p in prefixes {
                        for key in ["ipv4Prefix", "ipv6Prefix", "ip_prefix"] {
                            if let Some(s) = p.get(key).and_then(Value::as_str) {
                                push(s.to_string());
                            }
                        }
                    }
                }
                return out;
            }
        }
        "clash" => {
            for line in raw.lines() {
                let t = line.trim();
                if let Some(rest) = t.strip_prefix("- ") {
                    let v = rest.trim().trim_matches('\'').trim_matches('"');
                    let clean = v.strip_prefix("+.").unwrap_or(v);
                    if let Some((lhs, rhs)) = clean.split_once(',') {
                        let kind = lhs.trim().to_ascii_uppercase();
                        if matches!(
                            kind.as_str(),
                            "DOMAIN"
                                | "DOMAIN-SUFFIX"
                                | "HOST"
                                | "HOST-SUFFIX"
                                | "IP-CIDR"
                                | "IP-CIDR6"
                                | "IP6-CIDR"
                        ) {
                            let first = rhs.split(',').next().unwrap_or("").trim();
                            if !first.is_empty() && !first.eq_ignore_ascii_case("no-resolve") {
                                push(first.to_string());
                            }
                        }
                        continue;
                    }
                    push(clean.to_string());
                }
            }
            return out;
        }
        "surge_qx" => {
            for line in raw.lines() {
                let t = line.split('#').next().unwrap_or("").trim();
                if t.is_empty() {
                    continue;
                }
                let parts: Vec<&str> = t.split(',').map(str::trim).collect();
                if parts.len() >= 2 {
                    let kind = parts[0].to_ascii_uppercase();
                    if matches!(
                        kind.as_str(),
                        "DOMAIN"
                            | "DOMAIN-SUFFIX"
                            | "HOST"
                            | "HOST-SUFFIX"
                            | "IP-CIDR"
                            | "IP-CIDR6"
                            | "IP6-CIDR"
                    ) {
                        push(parts[1].to_string());
                        continue;
                    }
                }
                push(t.to_string());
            }
            return out;
        }
        "adblock_hosts" => {
            for line in raw.lines() {
                let t = line.split('#').next().unwrap_or("").trim();
                if t.is_empty() || t.starts_with('!') || t.starts_with('[') {
                    continue;
                }
                if let Some(rest) = t.strip_prefix("||") {
                    let dom = rest.split('^').next().unwrap_or("").split('$').next().unwrap_or("").trim();
                    if !dom.is_empty() && !dom.contains('*') {
                        push(dom.to_string());
                    }
                    continue;
                }
                let toks: Vec<&str> = t.split_whitespace().collect();
                if toks.len() >= 2 && (toks[0] == "0.0.0.0" || toks[0] == "127.0.0.1") {
                    push(toks[1].to_string());
                    continue;
                }
                push(t.to_string());
            }
            return out;
        }
        _ => {}
    }

    for entry in parse_inline_entries(raw) {
        push(entry);
    }
    out
}

fn write_list_file(base_dir: &str, category: &str, id: &str, entries: &[String]) -> Result<(), String> {
    if !is_valid_slug(category) || !is_valid_slug(id) {
        return Err(format!("invalid list ref '{category}/{id}'"));
    }
    let dir = Path::new(base_dir).join(category);
    fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    let path = dir.join(format!("{id}.txt"));
    let body = entries.join("\n") + if entries.is_empty() { "" } else { "\n" };
    crate::write_atomic(&path.to_string_lossy(), &body, 0o644)
}

fn sync_custom_list(base_dir: &str, rl: &RoutingListConfig) -> SyncResult {
    let list_ref = format!("custom/{}", rl.tag);
    if !is_valid_slug(&rl.tag) {
        return SyncResult {
            list_ref,
            ok: false,
            entry_count: 0,
            error: "invalid custom list tag".into(),
        };
    }
    let entries = match rl.source_type.as_str() {
        "url" => match fetch_url(&rl.source_url) {
            Ok(body) => parse_feed_entries(&body, &rl.format_parser),
            Err(e) => {
                return SyncResult {
                    list_ref,
                    ok: false,
                    entry_count: 0,
                    error: e,
                }
            }
        },
        _ => parse_inline_entries(&rl.inline_entries),
    };
    if let Err(e) = write_list_file(base_dir, "custom", &rl.tag, &entries) {
        return SyncResult {
            list_ref,
            ok: false,
            entry_count: 0,
            error: e,
        };
    }
    SyncResult {
        list_ref,
        ok: true,
        entry_count: entries.len(),
        error: String::new(),
    }
}

fn sync_preset_list(base_dir: &str, item: &CatalogList) -> SyncResult {
    let list_ref = format!("{}/{}", item.category, item.id);
    let mut entries = Vec::new();
    let mut last_err = String::new();

    if !item.builtin.is_empty() {
        entries.extend(item.builtin.iter().cloned());
    }
    for src in item.sources.iter().chain(item.fallback_sources.iter()) {
        match fetch_url(&src.url) {
            Ok(body) => {
                let parsed = parse_feed_entries(&body, &src.parser);
                if !parsed.is_empty() {
                    entries.extend(parsed);
                    if item.sources.len() == 1 {
                        break;
                    }
                }
            }
            Err(e) => last_err = e,
        }
    }
    if entries.is_empty() && !item.include.is_empty() {
        // Composite preset lists are resolved dynamically by lists::resolve_list_entries.
        return SyncResult {
            list_ref,
            ok: true,
            entry_count: 0,
            error: String::new(),
        };
    }
    if entries.is_empty() {
        return SyncResult {
            list_ref,
            ok: false,
            entry_count: 0,
            error: if last_err.is_empty() {
                "no entries fetched".into()
            } else {
                last_err
            },
        };
    }
    let dedup: Vec<String> = entries
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(MAX_ENTRIES)
        .collect();
    if let Err(e) = write_list_file(base_dir, &item.category, &item.id, &dedup) {
        return SyncResult {
            list_ref,
            ok: false,
            entry_count: 0,
            error: e,
        };
    }
    SyncResult {
        list_ref,
        ok: true,
        entry_count: dedup.len(),
        error: String::new(),
    }
}

fn referenced_preset_refs(cfg: &PluginConfig) -> BTreeSet<String> {
    let mut refs = BTreeSet::new();
    for prof in cfg.routing_profiles.values() {
        if !prof.enabled {
            continue;
        }
        for rule in prof.parsed_rules() {
            let r = rule.list.trim();
            if r.contains('/') && !r.starts_with("custom/") && r != "manual" {
                refs.insert(r.to_string());
            }
        }
    }
    refs
}

pub fn sync_lists(cfg: &PluginConfig, only_ref: Option<&str>, force: bool) -> Value {
    let base_dir = DEFAULT_LISTS_DIR;
    let mut meta = load_sync_meta(DEFAULT_LISTS_META);
    let now = now_secs();
    let catalog: Vec<CatalogList> = serde_json::from_str::<CatalogDoc>(CATALOG_JSON)
        .map(|d| d.lists)
        .unwrap_or_default();
    let referenced = referenced_preset_refs(cfg);
    let mut results = Vec::new();

    for rl in cfg.routing_lists.values() {
        if !rl.enabled {
            continue;
        }
        let rref = format!("custom/{}", rl.tag);
        if let Some(only) = only_ref {
            if only != rref {
                continue;
            }
        }
        if !force && rl.refresh_interval_hours > 0 {
            if let Some(prev) = meta.get(&rref) {
                if now.saturating_sub(prev.last_sync_ts) < (rl.refresh_interval_hours as u64) * 3600 {
                    continue;
                }
            }
        }
        let res = sync_custom_list(base_dir, rl);
        meta.insert(
            rref.clone(),
            SyncMetaEntry {
                last_sync_ts: now,
                entry_count: res.entry_count,
                last_error: res.error.clone(),
            },
        );
        results.push(res);
    }

    for item in &catalog {
        let rref = format!("{}/{}", item.category, item.id);
        let should_sync = match only_ref {
            Some(only) => only == rref,
            None => referenced.contains(&rref),
        };
        if !should_sync {
            continue;
        }
        if !force {
            if let Some(prev) = meta.get(&rref) {
                if now.saturating_sub(prev.last_sync_ts) < 24 * 3600 && prev.last_error.is_empty() {
                    continue;
                }
            }
        }
        let res = sync_preset_list(base_dir, item);
        meta.insert(
            rref,
            SyncMetaEntry {
                last_sync_ts: now,
                entry_count: res.entry_count,
                last_error: res.error.clone(),
            },
        );
        results.push(res);
    }

    let _ = save_sync_meta(DEFAULT_LISTS_META, &meta);
    let ok_all = results.iter().all(|r| r.ok);
    json!({
        "ok": ok_all,
        "synced": results.len(),
        "results": results,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_clash_singbox_surge_and_adblock_feeds() {
        let clash = "payload:\n  - '+.openai.com'\n  - 'IP-CIDR,1.2.3.0/24,no-resolve'\n";
        assert_eq!(
            parse_feed_entries(clash, "auto"),
            vec!["openai.com", "1.2.3.0/24"]
        );

        let sb = r#"{"version":2,"rules":[{"domain_suffix":["anthropic.com"],"ip_cidr":["10.0.0.0/8"]}]}"#;
        assert_eq!(
            parse_feed_entries(sb, "auto"),
            vec!["anthropic.com", "10.0.0.0/8"]
        );

        let surge = "DOMAIN-SUFFIX,netflix.com\nIP-CIDR,8.8.8.0/24,no-resolve\n";
        assert_eq!(
            parse_feed_entries(surge, "auto"),
            vec!["netflix.com", "8.8.8.0/24"]
        );

        let ab = "||ads.example.com^\n0.0.0.0 tracker.example.org\n";
        assert_eq!(
            parse_feed_entries(ab, "auto"),
            vec!["ads.example.com", "tracker.example.org"]
        );
    }

    #[test]
    fn syncs_inline_custom_list_to_temp_dir() {
        let tmp = std::env::temp_dir().join(format!("pc-list-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let rl = RoutingListConfig {
            enabled: true,
            tag: "my-inline".into(),
            source_type: "inline".into(),
            inline_entries: "example.com\n1.1.1.1/32\n".into(),
            ..Default::default()
        };
        let res = sync_custom_list(&tmp.to_string_lossy(), &rl);
        assert!(res.ok);
        assert_eq!(res.entry_count, 2);
        let content = fs::read_to_string(tmp.join("custom/my-inline.txt")).unwrap();
        assert!(content.contains("example.com"));
        let _ = fs::remove_dir_all(&tmp);
    }
}
