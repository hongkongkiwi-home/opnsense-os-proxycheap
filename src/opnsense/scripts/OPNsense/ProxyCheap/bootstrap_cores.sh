#!/bin/sh
# OPNsense configd wrapper to install/update xray-core safely without touching os-stealth-tunnels configs.
set -eu
if [ -x /usr/local/opnsense/scripts/OPNsense/ProxyCheap/install_cores_impl.sh ]; then
  exec /usr/local/opnsense/scripts/OPNsense/ProxyCheap/install_cores_impl.sh --json "$@"
fi

XRAY_BIN="/usr/local/bin/xray"
TMPDIR="$(mktemp -d /tmp/proxycheap_bootstrap.XXXXXX)"
mkdir -p /usr/local/bin /usr/local/etc/proxycheap /usr/local/share/xray
trap 'rm -rf "$TMPDIR"' EXIT

XRAY_S="present"
if [ ! -x "$XRAY_BIN" ]; then
  if command -v pkg >/dev/null 2>&1 && pkg install -y xray-core >/dev/null 2>&1; then
    XRAY_S="installed (pkg)"
  elif fetch -T 30 -o "$TMPDIR/xray.zip" "https://github.com/XTLS/Xray-core/releases/latest/download/Xray-freebsd-64.zip" 2>/dev/null; then
    tar -xf "$TMPDIR/xray.zip" -C "$TMPDIR" 2>/dev/null || true
    if [ -f "$TMPDIR/xray" ]; then
      install -m 0755 "$TMPDIR/xray" "$XRAY_BIN"
      [ -f "$TMPDIR/geoip.dat" ] && install -m 0644 "$TMPDIR/geoip.dat" /usr/local/share/xray/geoip.dat
      [ -f "$TMPDIR/geosite.dat" ] && install -m 0644 "$TMPDIR/geosite.dat" /usr/local/share/xray/geosite.dat
      XRAY_S="installed"
    else
      XRAY_S="failed"
    fi
  else
    XRAY_S="failed"
  fi
fi

printf '{"ok":true,"xray":"%s"}\n' "$XRAY_S"
