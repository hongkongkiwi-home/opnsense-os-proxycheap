<div align="center">

<img src="docs/images/banner.png" alt="OPNsense Proxy-Cheap" width="100%" />

# OPNsense Proxy-Cheap (`os-proxycheap`)

**Native OPNsense plugin & lightweight Rust daemon (`proxycheap-daemon`) to authenticate with Proxy-Cheap, sync upstream SOCKS5/HTTP proxies, manage WAN IP whitelisting and rotation, monitor health/failover, and route LAN/VLAN/Alias traffic via FreeBSD PF + Xray-core.**

<p>
  <a href="https://github.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap/actions/workflows/release.yml"><img src="https://github.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap/actions/workflows/release.yml/badge.svg" alt="CI Status" /></a>
  <a href="https://github.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap/releases/latest"><img src="https://img.shields.io/github/v/release/hongkongkiwi-selfhosted/opnsense-os-proxycheap?label=release" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-BSD--2--Clause-blue.svg" alt="License: BSD-2-Clause" /></a>
  <img src="https://img.shields.io/badge/OPNsense-24%20%2F%2025%20%2F%2026-D94F00.svg" alt="OPNsense 24 / 25 / 26" />
  <img src="https://img.shields.io/badge/FreeBSD-14%20%2F%2015%20amd64-AB2B28.svg" alt="FreeBSD 14 / 15 amd64" />
  <img src="https://img.shields.io/badge/daemon-Rust-000000.svg?logo=rust" alt="Rust Daemon" />
</p>

<p>
  <a href="#screenshot">Screenshot</a> ·
  <a href="#features">Features</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#development--tests">Development</a> ·
  <a href="#uninstall">Uninstall</a>
</p>

</div>

> Unofficial project. Not affiliated with Proxy-Cheap.

---

## Screenshot

> Showcase visual illustrating the **VPN → Upstream Proxies → Overview** panel.

![OPNsense Proxy-Cheap Dashboard](docs/images/dashboard.png)

---

## Features

- **Account Login & Sync**: Supports **API Key + API Secret** (`X-Api-Key` / `X-Api-Secret`, recommended for headless routers) and **Dashboard Session JWT** (`JWTproduction` / `JWTstaging`, sent as `Authorization: Bearer`). Validates credentials with `GET /account/balance` and syncs proxies from `GET /proxies`.
- **Proxy Lifecycle Actions**: 1-click **Set as Connection Default**, **Test Health/Latency/Exit IP**, **Whitelist Router WAN IP** (plus optional auto-whitelist), **Switch Protocol** (`HTTP` ↔ `SOCKS5`), **Change Auth Type**, **Rotate IP** (static mobile proxies), and **Auto-Extend** awareness.
- **Connection Default & Specific Routing**:
  - **Transparent Mode** (toggleable): FreeBSD `PF rdr` → dedicated `xray-core` `dokodemo-door` (`tproxy: redirect`) with TLS/HTTP SNI sniffing for domain-based split routing. Blocks external UDP/443 (QUIC) so browsers fall back to TCP/443 TLS for SNI routing.
  - **Explicit Local Proxy Mode**: Optional local SOCKS5 (`:10810`) and HTTP (`:18080`) listeners obeying the same default + routing rules, plus optional dedicated per-proxy local ports.
  - **Source Rules**: Match OPNsense interfaces, IP/CIDR subnets, or Firewall Aliases → specific proxy, Routing Profile, Direct WAN, or Block.
  - **Routing Profiles & Lists**: Curated Preset Lists (countries, AI services, streaming, split-tunnel, adblock; see [docs/PRESET_LISTS.md](docs/PRESET_LISTS.md)) + Custom Inline/URL/ASN Lists.
- **Native OPNsense Integration**: Lives under **VPN → Upstream Proxies** as its own area (Overview, Proxy List, Routing & Rules, Account & Settings, Diagnostics & Logs), persists in `/conf/config.xml`, includes Dashboard Widgets (`ProxyCheap` and `ProxyCheapProxies`), and ships `proxycheap_syslog()` + `OPNsense/Syslog/local/proxycheap.conf`.
- **Pluggable Proxy Providers**: Proxy-Cheap is one implementation behind a `ProxyProvider` boundary (`daemon/src/providers.rs`) selected by `general.provider`. The daemon exposes the registry and per-provider capability flags (`proxycheap-daemon providers`), and the GUI hides actions a provider does not support. Adding a vendor is covered in [docs/PROVIDERS.md](docs/PROVIDERS.md).
- **Coexistence & Integration with `os-stealth-tunnels`**:
  - Strictly isolated resources: PF anchor `proxycheap`, config `/usr/local/etc/proxycheap/xray.json`, PID `/var/run/proxycheap-xray.pid`, Xray API port `10086`, tproxy port `12346` (vs `stealthtunnels`'s `10085`/`12345`), and `/var/db/proxycheap*`.
  - PF rules automatically exclude `awg*` interfaces and `stealthtunnels` listen ports/exit IPs.
  - Opt-in **Sync to Stealth Tunnels Exit Nodes** upserts Proxy-Cheap proxies into `OPNsense\StealthTunnels\ExitNode` using deterministic `pc-<id>` tags so client/profile UUID links stay intact across credential/port/protocol updates.

---

## Architecture

```mermaid
flowchart LR
  LAN["LAN / VLAN / Aliases"] --> PF["FreeBSD PF rdr\n(anchor: proxycheap)"]
  PF --> Xray["Dedicated xray-core\n(:12346 / API :10086)"]
  Xray --> PC["Proxy-Cheap Upstreams\n(SOCKS5 / HTTP)"]
  Xray -.->|"Fallback / Direct"| WAN["Direct WAN"]
```

## Why `PF rdr` + `xray-core`?

Proxy-Cheap only provides **SOCKS5 and HTTP/HTTPS CONNECT** proxy endpoints (Layer 5/7), not Layer 3 VPN tunnels (WireGuard/OpenVPN). FreeBSD `PF` operates on IP packets and cannot execute SOCKS5/HTTP handshakes or read TLS SNI / HTTP Host headers. Turning `transparent_enabled` **OFF** disables all `PF rdr` rules if you only want local SOCKS5/HTTP proxy ports or `os-stealth-tunnels` Exit Node sync.

---

## Installation

> **Release status**: `os-proxycheap` (`1.0.0` in [Makefile](Makefile)) does not yet have a tagged `v*` `.pkg` release published to the `opnsense-packages` catalog. Use one of the source/SSH installation methods below today, or install via `opnsense-packages` once the first `v*` release is published.

### Option A — Deploy over SSH from macOS / Linux (Current)

Cross-compiles `proxycheap-daemon` for FreeBSD `amd64` via [`scripts/build-freebsd.sh`](scripts/build-freebsd.sh) if `dist/proxycheap-daemon-freebsd-amd64` is missing, then syncs the plugin files and daemon to your OPNsense host:

```sh
./scripts/deploy.sh root@192.168.1.1
```

### Option B — 1-Line Source Installer on OPNsense (Current)

Run as `root` on OPNsense (installs `xray-core` if missing and compiles `proxycheap-daemon` from source when no prebuilt binary is bundled — requires `pkg install -y rust` on the router):

```sh
fetch -o - https://raw.githubusercontent.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap/main/scripts/install.sh | sh
```

### Option C — Build FreeBSD `.pkg` (`1.0.0`)

```sh
./scripts/build-freebsd.sh
./scripts/build-pkg.sh
```

Run `scripts/build-pkg.sh` on FreeBSD/OPNsense to emit `dist/os-proxycheap-1.0.0.pkg` via `pkg create` (on macOS/Linux it stages `+MANIFEST` and `plist` under `dist/pkg-stage`).

### Option D — OPNsense Package Repository (`opnsense-packages`, Once Released)

Once a tagged `v*` release is published, `os-proxycheap` will be available through the unified [`hongkongkiwi-selfhosted/opnsense-packages`](https://github.com/hongkongkiwi-selfhosted/opnsense-packages) package repository:

```sh
fetch -o /tmp/bootstrap.sh https://github.com/hongkongkiwi-selfhosted/opnsense-packages/releases/latest/download/bootstrap.sh && sh /tmp/bootstrap.sh
pkg install -y os-proxycheap
```

---

## Development & Tests

```sh
cd daemon && cargo test
find src tests -name '*.php' -print0 | xargs -0 -n1 php -l
php tests/php_unit_test.php
```

## Uninstall

For source/SSH installs:

```sh
sh scripts/uninstall.sh          # keep /var/db/proxycheap*
sh scripts/uninstall.sh --purge  # remove state and generated configs
```

For package installs (once installed via `opnsense-packages` or `.pkg`):

```sh
pkg delete os-proxycheap
```

## Related OPNsense Plugins

Part of the [`hongkongkiwi-selfhosted`](https://github.com/hongkongkiwi-selfhosted) OPNsense plugin collection:

- **[`opnsense-packages`](https://github.com/hongkongkiwi-selfhosted/opnsense-packages)** — Unified signed FreeBSD/OPNsense `pkg` repository hosting `hongkongkiwi-selfhosted` plugins.
- **[`os-stealth-tunnels`](https://github.com/hongkongkiwi-selfhosted/opnsense-os-stealth-tunnels)** — Unified OPNsense plugin & Rust daemon for VLESS+Reality, Hysteria2, AmneziaWG, residential exit-node failover, and self-service client management.
- **[`os-rustdesk-server`](https://github.com/hongkongkiwi-selfhosted/opnsense-os-rustdesk-server)** — Native OPNsense plugin for managing a self-hosted RustDesk ID/rendezvous (`hbbs`) and relay (`hbbr`) server.

## License

BSD-2-Clause. See [LICENSE](LICENSE). For release notes, contribution guidelines, and security reporting, see [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).
