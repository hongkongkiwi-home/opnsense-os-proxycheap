# Preset Rule & GeoIP Lists

`os-proxycheap` shares the curated `lists/catalog.json` catalog covering GeoIP countries, split-tunneling, AI services, streaming, social/gaming, ad-blocking/privacy, and cloud/dev providers.

## Delivery

1. **GitHub Raw Mirror (`lists` branch)** — Automatically rebuilt weekly by `.github/workflows/update-lists.yml` from `lists/catalog.json` via `scripts/generate-lists.py`:
   ```text
   https://raw.githubusercontent.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap/lists/<format>/<category>/<id>.<ext>
   ```
2. **Local Daemon Sync** — `proxycheap-daemon sync-lists` caches referenced preset and custom lists under `/var/db/proxycheap/lists/<category>/<id>.txt` and tracks metadata in `/var/db/proxycheap/lists_meta.json`. When `os-stealth-tunnels` is installed, `lists.rs` also falls back to reading `/var/db/stealthtunnels/lists/` to avoid duplicating disk usage.

## Categories

- `countries` — 32 major countries (`cn`, `us`, `hk`, `tw`, `jp`, `sg`, `kr`, `gb`, `de`, `fr`, `nl`, `ca`, `au`, etc.) plus `eu` and `asia-east`.
- `split-tunnel` — `lan-private`, `china-direct-ip`, `china-direct-domains`, `gfw-proxy-domains`, `china-apple-direct`.
- `ai` — `ai-all`, `openai`, `anthropic`, `google-ai`, `github-copilot`, `cursor-codeium`, `perplexity-xai`, `meta-muse`, `fireworks-ai`, `openrouter`.
- `streaming` — `streaming-all`, `netflix`, `youtube`, `disney-plus`, `spotify`, `tiktok`, `twitch`, `bbc-iplayer`, `hbo-max`, `bilibili`.
- `social-gaming` — `telegram`, `discord`, `whatsapp`, `x-twitter`, `meta-instagram`, `reddit`, `steam`, `gaming-consoles`.
- `adblock-privacy` — `ads-hagezi-light`, `ads-oisd-small`, `ads-adguard`, `malware-phishing`, `trackers-telemetry`.
- `cloud-dev` — `github`, `google`, `apple`, `microsoft`, `cloudflare`, `aws`.

## Manual Usage

In **VPN → Upstream Proxies → Routing & Rules**, reference any preset list in a Routing Profile using `<category>/<id>` (for example `ai/openai`, `streaming/netflix`, or `countries/cn`), or click **Browse Preset Lists** to inspect the catalog.
