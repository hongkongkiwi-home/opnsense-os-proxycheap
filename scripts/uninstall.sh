#!/bin/sh
# Cleanly uninstall os-proxycheap from OPNsense.
# Usage: sh scripts/uninstall.sh [--purge]
set -eu

PURGE=0
if [ "${1:-}" = "--purge" ]; then
    PURGE=1
fi

echo "==> Stopping proxycheap-daemon, dedicated xray instance, and flushing PF anchor..."
if [ -x /usr/local/etc/rc.d/proxycheap ]; then
    /usr/local/etc/rc.d/proxycheap stop >/dev/null 2>&1 || true
else
    for pf in /var/run/proxycheap-daemon.pid /var/run/proxycheap-xray.pid; do
        PID=$(cat "$pf" 2>/dev/null || true)
        if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then
            kill -TERM "$PID" 2>/dev/null || true
        fi
        rm -f "$pf"
    done
fi
pfctl -a proxycheap -F all 2>/dev/null || true

echo "==> Removing plugin files..."
rm -f /usr/local/bin/proxycheap-daemon
rm -f /usr/local/etc/rc.d/proxycheap
rm -f /etc/rc.conf.d/proxycheap
rm -f /usr/local/etc/rc.syshook.d/start/90-proxycheap
rm -f /usr/local/etc/inc/plugins.inc.d/proxycheap.inc
rm -f /usr/local/opnsense/version/proxycheap
rm -f /usr/local/opnsense/service/conf/actions.d/actions_proxycheap.conf
rm -rf /usr/local/opnsense/service/templates/OPNsense/ProxyCheap
rm -f /usr/local/opnsense/www/js/widgets/ProxyCheap.js
rm -f /usr/local/opnsense/www/js/widgets/ProxyCheapProxies.js
rm -f /usr/local/opnsense/www/js/widgets/Metadata/ProxyCheap.xml
rm -rf /usr/local/opnsense/mvc/app/models/OPNsense/ProxyCheap
rm -rf /usr/local/opnsense/mvc/app/controllers/OPNsense/ProxyCheap
rm -rf /usr/local/opnsense/mvc/app/views/OPNsense/ProxyCheap
rm -rf /usr/local/opnsense/mvc/app/library/OPNsense/ProxyCheap
rm -rf /usr/local/opnsense/scripts/OPNsense/ProxyCheap

if [ "$PURGE" -eq 1 ]; then
    echo "==> Purging state and config files (/var/db/proxycheap*, /usr/local/etc/proxycheap)..."
    rm -rf /var/db/proxycheap /var/db/proxycheap_* /var/etc/proxycheap_pf.conf /usr/local/etc/proxycheap /var/log/proxycheap.log /var/log/proxycheap-xray.log
fi

echo "==> Flushing OPNsense plugin & menu caches..."
[ -f /usr/local/etc/rc.d/configd ] && /usr/local/etc/rc.d/configd restart >/dev/null 2>&1 || true
[ -f /usr/local/etc/rc.configure_plugins ] && /usr/local/etc/rc.configure_plugins POST_DEINSTALL >/dev/null 2>&1 || true
echo "==> os-proxycheap uninstalled."
