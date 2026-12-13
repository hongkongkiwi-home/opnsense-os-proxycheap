#!/bin/sh
TARGET="${1:-xray}"
LINES="${2:-120}"
case "$LINES" in
    ''|*[!0-9]*) LINES=120 ;;
esac
if [ "$LINES" -gt 500 ]; then
    LINES=500
fi

case "$TARGET" in
    xray)
        if [ -f /var/log/proxycheap-xray.log ]; then
            tail -n "$LINES" /var/log/proxycheap-xray.log
        else
            echo "No Xray log yet (/var/log/proxycheap-xray.log)."
        fi
        ;;
    daemon)
        if [ -f /var/log/system/latest.log ]; then
            grep -i proxycheap /var/log/system/latest.log | tail -n "$LINES" || true
        else
            echo "No system log found."
        fi
        ;;
    *)
        echo "Unknown log target: $TARGET"
        ;;
esac
