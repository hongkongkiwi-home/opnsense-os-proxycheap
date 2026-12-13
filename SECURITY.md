# Security Policy

Security is a core design goal of `os-proxycheap`. Please report vulnerabilities responsibly.

## Supported Versions

| Version | Supported |
| --- | --- |
| `1.x` | Yes |

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for suspected security vulnerabilities.

Instead, report privately using one of these channels:

1. **GitHub Security Advisories** (preferred): Open the repository's **Security** tab and click **Report a vulnerability**.
2. **Email**: Contact `andy@starship.nexus` with the subject `[SECURITY] os-proxycheap: <short summary>`.

Include the OPNsense / FreeBSD release, plugin version/commit, reproduction steps, and potential impact. Expect an initial acknowledgement within **72 hours**.

## Security Architecture

- **Safe defaults**: Plugin enablement, transparent PF redirect, IPv6 redirect, auto-whitelist, and `os-stealth-tunnels` sync are all disabled by default.
- **Credential protection**: Proxy-Cheap API keys, secrets, session JWTs, and proxy passwords are sent via `curl -K -` stdin config (never in process `argv`/`ps`), and generated files (`/var/db/proxycheap_*`, `/usr/local/etc/proxycheap/xray.json`) are written atomically with mode `0600`.
- **No redirect following**: Proxy-Cheap API calls pass `--max-redirs 0` so login redirects are rejected as auth errors instead of leaking credentials or parsing HTML.
- **Anti-loop & SSRF guards**: Xray blocks loopback destinations (`127.0.0.0/8`, `::1/128`), and PF `<proxycheap_bypass>` excludes RFC1918, router interface IPs, upstream Proxy-Cheap IPs, and `os-stealth-tunnels` exit hosts.
- **Strict PF token validation**: Interface names, IPs, CIDRs, and OPNsense alias names are validated against allowlists before rendering `/var/etc/proxycheap_pf.conf`.
