use crate::config::PluginConfig;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub const DEFAULT_LISTS_DIR: &str = "/var/db/proxycheap/lists";
pub const SHARED_STEALTHTUNNELS_LISTS_DIR: &str = "/var/db/stealthtunnels/lists";
pub const CATALOG_JSON: &str = include_str!("../../lists/catalog.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogDoc {
    #[serde(default)]
    pub lists: Vec<CatalogList>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogList {
    pub id: String,
    pub category: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub default_policy: String,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub builtin: Vec<String>,
}

pub fn load_catalog() -> Vec<CatalogList> {
    serde_json::from_str::<CatalogDoc>(CATALOG_JSON)
        .map(|d| d.lists)
        .unwrap_or_default()
}

pub fn catalog_json_summary() -> Value {
    let lists = load_catalog();
    let items: Vec<Value> = lists
        .iter()
        .map(|l| {
            json!({
                "ref": format!("{}/{}", l.category, l.id),
                "id": l.id,
                "category": l.category,
                "name": if l.name.is_empty() { &l.id } else { &l.name },
                "description": l.description,
                "kind": l.kind,
                "default_policy": l.default_policy,
            })
        })
        .collect();
    json!({ "lists": items })
}

pub fn is_valid_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn parse_inline_entries(raw: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for part in raw.split(|c: char| c == '\n' || c == '\r' || c == ',' || c == ';') {
        let line = part.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if seen.insert(line.to_string()) {
            out.push(line.to_string());
        }
    }
    out
}

pub fn split_domain_entry(entry: &str) -> (&str, &str) {
    if let Some(rest) = entry.strip_prefix("domain:") {
        ("domain", rest.trim())
    } else if let Some(rest) = entry.strip_prefix("full:") {
        ("full", rest.trim())
    } else if let Some(rest) = entry.strip_prefix("keyword:") {
        ("keyword", rest.trim())
    } else if let Some(rest) = entry.strip_prefix("regexp:") {
        ("regexp", rest.trim())
    } else {
        ("domain", entry.trim())
    }
}

pub fn split_entries_by_type(entries: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut v4 = Vec::new();
    let mut v6 = Vec::new();
    let mut domains = Vec::new();
    for e in entries {
        let s = e.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let ip_part = s.split('/').next().unwrap_or(s);
        if ip_part.parse::<std::net::Ipv4Addr>().is_ok() {
            v4.push(if s.contains('/') {
                s.to_string()
            } else {
                format!("{s}/32")
            });
        } else if ip_part.parse::<std::net::Ipv6Addr>().is_ok() {
            v6.push(if s.contains('/') {
                s.to_string()
            } else {
                format!("{s}/128")
            });
        } else {
            domains.push(s.to_string());
        }
    }
    (v4, v6, domains)
}

fn read_list_file(base_dir: &str, category: &str, id: &str) -> Option<Vec<String>> {
    if !is_valid_slug(category) || !is_valid_slug(id) {
        return None;
    }
    let path = Path::new(base_dir).join(category).join(format!("{id}.txt"));
    let text = fs::read_to_string(path).ok()?;
    let entries = parse_inline_entries(&text);
    if entries.is_empty() {
        None
    } else {
        Some(entries)
    }
}

pub fn resolve_list_entries(cfg: &PluginConfig, list_ref: &str) -> Vec<String> {
    let Some((cat, id)) = list_ref.trim().split_once('/') else {
        return Vec::new();
    };
    if cat == "custom" {
        if let Some(rl) = cfg
            .routing_lists
            .values()
            .find(|l| l.enabled && l.tag == id)
        {
            if let Some(cached) = read_list_file(DEFAULT_LISTS_DIR, "custom", id) {
                return apply_excludes(cached, &rl.exclude_entries);
            }
            if !rl.inline_entries.trim().is_empty() {
                return apply_excludes(parse_inline_entries(&rl.inline_entries), &rl.exclude_entries);
            }
        }
        return Vec::new();
    }

    if let Some(entries) = read_list_file(DEFAULT_LISTS_DIR, cat, id) {
        return entries;
    }
    // Reuse os-stealth-tunnels's synced preset lists if present on the router.
    if let Some(entries) = read_list_file(SHARED_STEALTHTUNNELS_LISTS_DIR, cat, id) {
        return entries;
    }
    let catalog = load_catalog();
    if let Some(meta) = catalog.iter().find(|l| l.category == cat && l.id == id) {
        if !meta.builtin.is_empty() {
            return meta.builtin.iter().map(|s| s.to_string()).collect();
        }
        let mut combined = Vec::new();
        for inc in &meta.include {
            let inc_ref = if inc.contains('/') {
                inc.clone()
            } else {
                format!("countries/{inc}")
            };
            combined.extend(resolve_list_entries(cfg, &inc_ref));
        }
        return combined;
    }
    Vec::new()
}

fn apply_excludes(entries: Vec<String>, exclude_raw: &str) -> Vec<String> {
    let excludes: BTreeSet<String> = parse_inline_entries(exclude_raw).into_iter().collect();
    if excludes.is_empty() {
        return entries;
    }
    entries
        .into_iter()
        .filter(|e| !excludes.contains(e))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_ipv4_ipv6_and_domains() {
        let entries = parse_inline_entries("1.2.3.4\n10.0.0.0/8 # private\n2001:db8::1\nopenai.com, full:api.openai.com");
        let (v4, v6, dom) = split_entries_by_type(&entries);
        assert_eq!(v4, vec!["1.2.3.4/32", "10.0.0.0/8"]);
        assert_eq!(v6, vec!["2001:db8::1/128"]);
        assert_eq!(dom, vec!["openai.com", "full:api.openai.com"]);
    }

    #[test]
    fn catalog_loads_presets() {
        assert!(!load_catalog().is_empty());
    }

    #[test]
    fn catalog_includes_ai_provider_presets() {
        let catalog = load_catalog();
        for id in ["meta-muse", "fireworks-ai", "openrouter"] {
            let list = catalog
                .iter()
                .find(|l| l.category == "ai" && l.id == id)
                .unwrap_or_else(|| panic!("missing preset ai/{id}"));
            assert!(!list.builtin.is_empty(), "ai/{id} has no builtin domains");
        }
        let ai_all = catalog
            .iter()
            .find(|l| l.category == "ai" && l.id == "ai-all")
            .expect("missing preset ai/ai-all");
        for id in ["meta-muse", "fireworks-ai", "openrouter"] {
            assert!(ai_all.include.iter().any(|i| i == id), "ai/ai-all omits {id}");
        }
    }
}
