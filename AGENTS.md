# AGENTS.md — OPNsense Proxy-Cheap (`os-proxycheap`)

## Architecture
- **OPNsense MVC Plugin (`src/opnsense/mvc/`):** PHP 8 + Volt + XML models under `OPNsense\ProxyCheap` (`General`, `UpstreamProxy`, `SourceRule`, `RoutingProfile`, `RoutingList`).
- **Rust Daemon (`daemon/`):** `proxycheap-daemon` handles Proxy-Cheap API/JWT auth, proxy sync, WAN IP whitelisting, health probes, PF anchor rendering, and dedicated `xray-core` lifecycle.
- **Stealth Tunnels Sync (`src/opnsense/scripts/OPNsense/ProxyCheap/sync_stealthtunnels.php`):** Opt-in upsert of synced proxies into `OPNsense\StealthTunnels\ExitNode` with `pc-<id>` tags.

## Commands
```sh
# PHP syntax & unit tests
find src tests -name '*.php' -print0 | xargs -0 -n1 php -l
php tests/php_unit_test.php

# Rust unit tests
cd daemon && cargo test

# Cross-compile FreeBSD amd64 binary (reuses ../opnsense-os-stealth-tunnels/.freebsd-sysroot if present)
./scripts/build-freebsd.sh

# Deploy to OPNsense over SSH
./scripts/deploy.sh root@192.168.30.1
```

## Non-Obvious Invariants
- **Strict isolation from `os-stealth-tunnels`:** Never touch `/usr/local/etc/xray/config.json` or `/usr/local/etc/rc.d/xray`. Always use `/usr/local/etc/proxycheap/xray.json`, PID `/var/run/proxycheap-xray.pid`, PF anchor `proxycheap`, Xray API `10086`, and tproxy `12346`.
- **Safe defaults:** Plugin enablement, transparent PF redirect, IPv6 redirect, and Stealth Tunnels sync default to off.
- **PF rule order:** Keep `nat`/`rdr` rules strictly before `pass`/`block` rules in PF anchor `proxycheap`.
