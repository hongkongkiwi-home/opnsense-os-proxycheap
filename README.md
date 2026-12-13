# OPNsense Proxy-Cheap (`os-proxycheap`)

Native OPNsense plugin and lightweight pure-Rust daemon (`proxycheap-daemon`) to authenticate with [Proxy-Cheap](https://proxy-cheap.com/), sync upstream SOCKS5/HTTP proxies, manage WAN IP whitelisting and rotation, monitor proxy health/failover, and route LAN/VLAN/Alias traffic or local SOCKS5/HTTP proxy listeners via **FreeBSD PF + Xray-core**.

> Unofficial project. Not affiliated with Proxy-Cheap.

## Features

- **Account Login & Sync**: Supports **API Key + API Secret** (`X-Api-Key` / `X-Api-Secret`, recommended for headless routers) and **Dashboard Session JWT** (`JWTproduction` / `JWTstaging`, sent as `Authorization: Bearer`, matching Proxy-Cheap's browser extension). Validates credentials with `GET /account/balance` and syncs proxies from `GET /proxies`.
- **Proxy Lifecycle Actions**: 1-click **Set as Connection Default**, **Test Health/Latency/Exit IP**, **Whitelist Router WAN IP** (plus optional auto-whitelist), **Switch Protocol** (`HTTP` ↔ `SOCKS5`), **Change Auth Type**, **Rotate IP** (static mobile proxies), and **Auto-Extend** awareness.
- **Connection Default & Specific Routing**:
  - **Transparent Mode** (toggleable): FreeBSD `PF rdr` → dedicated `xray-core` `dokodemo-door` (`tproxy: redirect`) with TLS/HTTP SNI sniffing for domain-based split routing. Blocks external UDP/443 (QUIC) so browsers fall back to TCP/443 TLS for SNI routing.
  - **Explicit Local Proxy Mode**: Optional local SOCKS5 (`:10810`) and HTTP (`:18080`) listeners obeying the same default + routing rules, plus optional dedicated per-proxy local ports.
  - **Source Rules**: Match OPNsense interfaces, IP/CIDR subnets, or Firewall Aliases → specific proxy, Routing Profile, Direct WAN, or Block.
  - **Routing Profiles & Lists**: Curated Preset Lists (countries, AI services, streaming, split-tunnel, adblock) + Custom Inline/URL/ASN Lists.
- **Coexistence & Integration with `os-selfservicevpn`**:
  - Strictly isolated resources: PF anchor `proxycheap`, config `/usr/local/etc/proxycheap/xray.json`, PID `/var/run/proxycheap-xray.pid`, Xray API port `10086`, tproxy port `12346` (vs `selfservicevpn`'s `10085`/`12345`), and `/var/db/proxycheap*`.
  - PF rules automatically exclude `awg*` interfaces and `selfservicevpn` listen ports/exit IPs.
  - Opt-in **Sync to Self-Service VPN Exit Nodes** upserts Proxy-Cheap proxies into `OPNsense\SelfServiceVPN\ExitNode` using deterministic `pc-<id>` tags so client/profile UUID links stay intact across credential/port/protocol updates.

## Why `PF rdr` + `xray-core`?

Proxy-Cheap only provides **SOCKS5 and HTTP/HTTPS CONNECT** proxy endpoints (Layer 5/7), not Layer 3 VPN tunnels (WireGuard/OpenVPN). FreeBSD `PF` operates on IP packets and cannot execute SOCKS5/HTTP handshakes or read TLS SNI / HTTP Host headers. Turning `transparent_enabled` **OFF** disables all `PF rdr` rules if you only want local SOCKS5/HTTP proxy ports or `os-selfservicevpn` Exit Node sync.

## Installation

### Option A — Deploy over SSH from macOS / Linux

```sh
./scripts/deploy.sh root@192.168.1.1
```

### Option B — 1-Line Installer on OPNsense

```sh
fetch -o - https://raw.githubusercontent.com/hongkongkiwi/opnsense-os-proxycheap/main/scripts/install.sh | sh
```

### Option C — Build FreeBSD `.pkg`

```sh
./scripts/build-freebsd.sh
./scripts/build-pkg.sh
```

## Development & Tests

```sh
cd daemon && cargo test
find src -name '*.php' -print0 | xargs -0 -n1 php -l
php tests/php_unit_test.php
```

## Uninstall

```sh
sh scripts/uninstall.sh          # keep /var/db/proxycheap*
sh scripts/uninstall.sh --purge  # remove state and generated configs
```

## Related OPNsense Plugins

- **[`os-selfservicevpn`](https://github.com/hongkongkiwi/opnsense-os-selfservice-vpn)** — Unified OPNsense plugin & Rust daemon for VLESS+Reality, Hysteria2, AmneziaWG, residential exit-node failover, and self-service client management.
- **[`os-rustdesk-server`](https://github.com/hongkongkiwi/opnsense-os-rustdesk-server)** — Native OPNsense plugin for managing a self-hosted RustDesk ID/rendezvous (`hbbs`) and relay (`hbbr`) server.

## License

BSD-2-Clause. See [LICENSE](LICENSE).
