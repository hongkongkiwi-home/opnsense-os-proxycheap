#!/bin/sh
# 1-line installer for os-proxycheap on OPNsense (run as root).
set -eu

REPO_URL="${PROXYCHEAP_REPO_URL:-https://github.com/hongkongkiwi-selfhosted/opnsense-os-proxycheap}"
TMPDIR="$(mktemp -d /tmp/proxycheap-install.XXXXXX)"
trap 'rm -rf "$TMPDIR"' EXIT

echo "==> Installing xray-core prerequisite (if missing)..."
if command -v pkg >/dev/null 2>&1 && ! pkg info -e xray-core >/dev/null 2>&1; then
    pkg install -y xray-core >/dev/null 2>&1 || echo "WARN: could not install xray-core via pkg; install it manually."
fi

echo "==> Downloading opnsense-os-proxycheap..."
fetch -o "$TMPDIR/src.tar.gz" "${REPO_URL}/archive/refs/heads/main.tar.gz"
tar -xzf "$TMPDIR/src.tar.gz" -C "$TMPDIR"
SRC_DIR="$(find "$TMPDIR" -maxdepth 1 -type d -name 'opnsense-os-proxycheap-*' | head -n 1)"
if [ -z "$SRC_DIR" ]; then
    echo "ERROR: failed to extract source archive" >&2
    exit 1
fi

echo "==> Copying plugin files to /usr/local/..."
cp -R "$SRC_DIR/src/etc" "$SRC_DIR/src/opnsense" /usr/local/
chmod 0755 /usr/local/etc/rc.d/proxycheap \
           /usr/local/etc/rc.syshook.d/start/90-proxycheap \
           /usr/local/opnsense/scripts/OPNsense/ProxyCheap/*

if [ -f "$SRC_DIR/dist/proxycheap-daemon-freebsd-amd64" ]; then
    install -m 0755 "$SRC_DIR/dist/proxycheap-daemon-freebsd-amd64" /usr/local/bin/proxycheap-daemon
else
    echo "==> Building proxycheap-daemon from source..."
    if ! command -v cargo >/dev/null 2>&1; then
        echo "ERROR: cargo not found. Install rust ('pkg install -y rust') or copy proxycheap-daemon-freebsd-amd64 from GitHub Releases." >&2
        exit 1
    fi
    (cd "$SRC_DIR/daemon" && cargo build --release && install -m 0755 target/release/proxycheap-daemon /usr/local/bin/proxycheap-daemon)
fi

if [ -f /usr/local/etc/rc.d/configd ]; then
    /usr/local/etc/rc.d/configd restart
fi
if [ -f /usr/local/opnsense/mvc/script/run_migrations.php ]; then
    /usr/local/opnsense/mvc/script/run_migrations.php OPNsense/ProxyCheap
fi
if [ -x /usr/local/sbin/configctl ]; then
    /usr/local/sbin/configctl template reload OPNsense/ProxyCheap >/dev/null 2>&1 || true
fi
if [ -f /usr/local/etc/rc.configure_plugins ]; then
    /usr/local/etc/rc.configure_plugins POST_INSTALL
fi
/usr/local/etc/rc.syshook.d/start/90-proxycheap --no-reconfigure || true

echo "==> os-proxycheap installed! Open OPNsense GUI -> VPN -> Upstream Proxies"
