# Changelog

All notable changes to `os-proxycheap` are documented in this file.

## [Unreleased]

### Added
- Pluggable proxy providers: a `ProxyProvider` trait, a provider registry in `daemon/src/providers.rs`, and a `general.provider` setting (default `proxycheap`), so another upstream proxy vendor can be added without touching routing, rendering, health checks, or lists. `proxycheap-daemon providers` exposes the registry and capability flags to the GUI, which hides actions a provider does not implement. See `docs/PROVIDERS.md`.
- Preset lists `ai/meta-muse`, `ai/fireworks-ai`, and `ai/openrouter` for Meta Muse (Facebook AI), Fireworks AI, and OpenRouter traffic, all folded into the `ai/ai-all` aggregate.

### Changed
- Menu moved from **Services → Proxy-Cheap** to **VPN → Upstream Proxies**, so it sits beside the tunnel and egress plugins in its own area. OPNsense renders three menu levels (`layout_partials/base_menu_system.volt`), so the five pages hang directly off Upstream Proxies instead of a nested Proxy-Cheap submenu; the former Upstream Proxies page is now **Proxy List** to avoid repeating the container name. Page URLs, ACL id (`page-services-proxycheap`), config root, and dashboard widget links are unchanged, so existing privileges, bookmarks, and widget links keep working.

## [1.0.0] - 2026-12-13

### Added
- Native OPNsense plugin (`os-proxycheap`) under **Services → Proxy-Cheap** with Overview, Upstream Proxies, Routing & Rules, Account & Settings, and Diagnostics & Logs sections plus an OPNsense dashboard widget.
- Pure-Rust daemon (`proxycheap-daemon`) cross-compiled for FreeBSD 14 amd64 with zero C/OpenSSL dependencies.
- Proxy-Cheap REST API integration supporting API Key + Secret (`X-Api-Key` / `X-Api-Secret`) and Dashboard Session JWT (`JWTproduction` / `JWTstaging`, `Authorization: Bearer`) with `curl -K -` stdin credentials, `--max-redirs 0` auth redirect detection, lenient JSON deserialization, balance check, and proxy sync.
- Proxy lifecycle actions: Set as Connection Default, Health/Latency/Exit-IP probing with hysteresis and 90%/75% congestion spillover, WAN IP whitelisting (one-click and auto-whitelist), protocol switching (`HTTP` ↔ `SOCKS5`), auth type switching, mobile IP rotation, and auto-extend toggle.
- Routing engine: toggleable transparent `PF rdr` → dedicated `xray-core` `dokodemo-door` (`tproxy: redirect`), explicit local SOCKS5/HTTP proxy listeners, per-proxy dedicated local ports, Source Rules (interface / CIDR / OPNsense alias), Routing Profiles with Visual Rule Builder, and Preset + Custom Routing List syncing (`lists_sync.rs`).
- Coexistence and integration with `os-stealth-tunnels`: isolated PF anchor (`proxycheap`), config (`/usr/local/etc/proxycheap/xray.json`), PID (`/var/run/proxycheap-xray.pid`), ports (`10086`/`12346`), automatic `awg*` exclusion, and opt-in `sync_stealthtunnels.php` Exit Node sync with deterministic `pc-<id>` tags.
- Full repository tooling parity: `scripts/generate-lists.py`, `scripts/install-cores.sh`, `bootstrap_cores.sh`, `.github/workflows/update-lists.yml`, issue/PR templates, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, and `docs/PRESET_LISTS.md`.
