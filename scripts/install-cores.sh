#!/bin/sh
# OPNsense-compliant FreeBSD amd64 installer/updater for xray-core used by os-proxycheap.
# Prefers official OPNsense/FreeBSD `pkg install xray-core` and never overwrites
# /usr/local/etc/xray/config.json or /usr/local/etc/rc.d/xray (owned by os-stealth-tunnels if installed).
set -eu

FORCE=0
JSON_OUT=0
for arg in "$@"; do
  case "$arg" in
    --force) FORCE=1 ;;
    --json) JSON_OUT=1 ;;
  esac
done

XRAY_BIN="${XRAY_BIN:-/usr/local/bin/xray}"
XRAY_DAT_DIR="/usr/local/share/xray"
TMPDIR="$(mktemp -d /tmp/proxycheap_bootstrap.XXXXXX)"
mkdir -p /usr/local/bin /usr/local/etc/proxycheap "$XRAY_DAT_DIR"
trap 'rm -rf "$TMPDIR"' EXIT

log() {
  if [ "$JSON_OUT" -eq 0 ]; then
    echo "==> $*"
  fi
}

fetch_file() {
  URL="$1"
  OUT="$2"
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --connect-timeout 15 --max-time 120 -o "$OUT" "$URL"
  else
    fetch -T 30 -o "$OUT" "$URL"
  fi
}

HAS_PKG=0
if command -v pkg >/dev/null 2>&1; then
  HAS_PKG=1
fi

XRAY_STATUS="present"
if [ "$HAS_PKG" -eq 1 ] && pkg info -e xray-core >/dev/null 2>&1; then
  if [ "$FORCE" -eq 1 ]; then
    log "Upgrading OPNsense pkg xray-core..."
    pkg upgrade -y xray-core >/dev/null 2>&1 && XRAY_STATUS="upgraded (pkg)" || XRAY_STATUS="present (pkg)"
  else
    XRAY_STATUS="present (pkg)"
  fi
elif [ "$FORCE" -eq 1 ] || [ ! -x "$XRAY_BIN" ]; then
  if [ "$HAS_PKG" -eq 1 ] && pkg install -y xray-core >/dev/null 2>&1; then
    XRAY_STATUS="installed (pkg)"
  else
    log "xray-core pkg unavailable; downloading official FreeBSD amd64 release..."
    XRAY_URL="https://github.com/XTLS/Xray-core/releases/latest/download/Xray-freebsd-64.zip"
    if fetch_file "$XRAY_URL" "$TMPDIR/xray.zip"; then
      mkdir -p "$TMPDIR/xray_extract"
      if command -v unzip >/dev/null 2>&1; then
        unzip -oq "$TMPDIR/xray.zip" -d "$TMPDIR/xray_extract"
      else
        tar -xf "$TMPDIR/xray.zip" -C "$TMPDIR/xray_extract"
      fi
      if [ -f "$TMPDIR/xray_extract/xray" ]; then
        install -m 0755 "$TMPDIR/xray_extract/xray" "$XRAY_BIN"
        [ -f "$TMPDIR/xray_extract/geoip.dat" ] && install -m 0644 "$TMPDIR/xray_extract/geoip.dat" "$XRAY_DAT_DIR/geoip.dat"
        [ -f "$TMPDIR/xray_extract/geosite.dat" ] && install -m 0644 "$TMPDIR/xray_extract/geosite.dat" "$XRAY_DAT_DIR/geosite.dat"
        XRAY_STATUS="installed"
      else
        XRAY_STATUS="failed"
      fi
    else
      XRAY_STATUS="failed"
    fi
  fi
fi

if [ "$JSON_OUT" -eq 1 ]; then
  printf '{"ok":true,"xray":"%s"}\n' "$XRAY_STATUS"
else
  log "xray-core status: $XRAY_STATUS"
fi
