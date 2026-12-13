# Contributing to OPNsense Proxy-Cheap

Thanks for your interest in improving `os-proxycheap`! Every bug report, documentation fix, test case, and pull request helps make this plugin stronger for the OPNsense community.

## Repository Layout

| Path | Description |
| --- | --- |
| `src/` | Thin OPNsense MVC plugin (PHP controllers, XML models/forms/ACLs/menus, Volt UI, `configd` actions, dashboard widget). |
| `daemon/` | Lightweight pure-Rust daemon (`proxycheap-daemon`) handling Proxy-Cheap API calls, health probing, failover, list syncing, and Xray/PF rendering. |
| `lists/` | Curated Preset Lists catalog (`catalog.json`). |
| `scripts/` | Cross-compilation (`build-freebsd.sh`), `.pkg` staging (`build-pkg.sh`), SSH deploy (`deploy.sh`), installers (`install.sh`, `install-cores.sh`), uninstaller (`uninstall.sh`), and preset list generator (`generate-lists.py`). |
| `tests/` | PHP unit tests and XML model checks (`php_unit_test.php`). |
| `.github/` | CI workflows (`release.yml`, `update-lists.yml`), issue forms, and PR template. |

## Local Development Checks

```sh
# 1. Rust daemon unit tests
cd daemon && cargo test

# 2. PHP syntax check across all plugin files
find src -name '*.php' -print0 | xargs -0 -n1 php -l

# 3. PHP unit tests & XML validation
php tests/php_unit_test.php

# 4. Python & shell script syntax checks
python3 -m py_compile scripts/generate-lists.py
sh -n scripts/*.sh src/opnsense/scripts/OPNsense/ProxyCheap/*.sh

# 5. FreeBSD amd64 cross-compile & .pkg staging
./scripts/build-freebsd.sh
./scripts/build-pkg.sh
```

## Coding & Safety Guidelines

- **Safe defaults first** — plugin enablement, transparent PF redirect, IPv6 redirect, auto-whitelist, and `os-stealth-tunnels` sync default to OFF.
- **No secrets in `argv` or git** — pass API keys, secrets, JWTs, and proxy passwords via `curl -K -` stdin or `0600` temp files.
- **Preserve `os-stealth-tunnels` isolation** — never touch `/usr/local/etc/xray/config.json`, `/usr/local/etc/rc.d/xray`, ports `10085`/`12345`, or `awg*` interfaces.
- **Commit messages** — follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `chore:`, `ci:`).
