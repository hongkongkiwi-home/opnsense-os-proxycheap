#!/bin/sh
# Build a native FreeBSD/OPNsense .pkg archive (os-proxycheap-1.0.0.pkg).
# Run on FreeBSD/OPNsense (uses `pkg create`), or stage the package tree on macOS/Linux.
set -eu

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DEFAULT_ABI="$(pkg config ABI 2>/dev/null || echo FreeBSD:15:amd64)"
ABI="${PROXYCHEAP_ABI:-${DEFAULT_ABI}}"
DEFAULT_VERSION="$(awk -F= '/^PLUGIN_VERSION/ {gsub(/[ \t]/, "", $2); print $2; exit}' "$REPO_ROOT/Makefile" 2>/dev/null || echo 1.0.0)"
VERSION="${PROXYCHEAP_VERSION:-${DEFAULT_VERSION:-1.0.0}}"
STAGE="$REPO_ROOT/dist/pkg-stage"
OUT_DIR="$REPO_ROOT/dist"

rm -rf "$STAGE"
mkdir -p "$STAGE/usr/local/bin" "$OUT_DIR"

if [ ! -f "$REPO_ROOT/dist/proxycheap-daemon-freebsd-amd64" ]; then
  echo "ERROR: dist/proxycheap-daemon-freebsd-amd64 not found. Run scripts/build-freebsd.sh first." >&2
  exit 1
fi

cp -R "$REPO_ROOT/src/etc" "$REPO_ROOT/src/opnsense" "$STAGE/usr/local/"
mkdir -p "$STAGE/usr/local/opnsense/scripts/OPNsense/ProxyCheap"
install -m 0755 "$REPO_ROOT/scripts/install-cores.sh" "$STAGE/usr/local/opnsense/scripts/OPNsense/ProxyCheap/install_cores_impl.sh"
install -m 0755 "$REPO_ROOT/dist/proxycheap-daemon-freebsd-amd64" "$STAGE/usr/local/bin/proxycheap-daemon"
chmod 0755 "$STAGE/usr/local/etc/rc.d/proxycheap" \
           "$STAGE/usr/local/etc/rc.syshook.d/start/90-proxycheap" \
           "$STAGE/usr/local/opnsense/scripts/OPNsense/ProxyCheap/"* 2>/dev/null || true

(cd "$STAGE" && find usr -type f | sed 's|^|/|' | sort) > "$STAGE/plist"

cat >"$STAGE/+MANIFEST" <<EOF
name: "os-proxycheap"
version: "${VERSION}"
origin: "net/os-proxycheap"
categories: ["net"]
licenses: ["BSD2CLAUSE"]
comment: "Proxy-Cheap account sync & policy routing plugin for OPNsense (PF + Xray-core)"
www: "https://github.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap"
maintainer: "andy@starship.nexus"
prefix: "/"
abi: "${ABI}"
desc: "OPNsense plugin + lightweight Rust daemon to authenticate with Proxy-Cheap, sync upstream SOCKS5/HTTP proxies, manage WAN IP whitelisting and rotation, and route LAN/VLAN/alias traffic or local proxy listeners via FreeBSD PF + Xray-core. Coexists cleanly with os-stealth-tunnels."
scripts: {
  post-install: "if [ -f /usr/local/etc/rc.d/configd ]; then /usr/local/etc/rc.d/configd restart; fi\nif [ -f /usr/local/opnsense/mvc/script/run_migrations.php ]; then /usr/local/opnsense/mvc/script/run_migrations.php OPNsense/ProxyCheap; fi\nif [ -x /usr/local/sbin/configctl ]; then /usr/local/sbin/configctl template reload OPNsense/ProxyCheap >/dev/null 2>&1 || true; /usr/local/sbin/configctl template reload OPNsense/Syslog >/dev/null 2>&1 || true; /usr/local/sbin/configctl syslog reload >/dev/null 2>&1 || true; fi\nif [ -f /usr/local/etc/rc.configure_plugins ]; then /usr/local/etc/rc.configure_plugins POST_INSTALL; fi\n/usr/local/etc/rc.syshook.d/start/90-proxycheap --no-reconfigure >/dev/null 2>&1 || true"
  pre-deinstall: "[ -x /usr/local/etc/rc.d/proxycheap ] && /usr/local/etc/rc.d/proxycheap stop >/dev/null 2>&1 || true; pfctl -a proxycheap -F all >/dev/null 2>&1 || true; rm -f /etc/rc.conf.d/proxycheap"
  post-deinstall: "if [ -f /usr/local/etc/rc.configure_plugins ]; then /usr/local/etc/rc.configure_plugins POST_DEINSTALL; fi"
}
EOF

if command -v pkg >/dev/null 2>&1 && [ "$(uname -s)" = "FreeBSD" ]; then
  pkg create -M "$STAGE/+MANIFEST" -r "$STAGE" -p "$STAGE/plist" -o "$OUT_DIR"
  ls -lh "$OUT_DIR/os-proxycheap-${VERSION}.pkg"
else
  echo "==> Staged FreeBSD package manifest & plist in $STAGE (run on FreeBSD with 'pkg create' to emit .pkg)"
fi
