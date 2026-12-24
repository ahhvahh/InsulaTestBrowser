#!/bin/sh
set -eu
umask 077
test -s /state/vnc.pass
mkdir -p /state/profile
pids=""
chrome=""
cleanup() {
    trap - TERM INT EXIT
    if [ -n "$chrome" ]; then
        kill -TERM "$chrome" 2>/dev/null || true
        wait "$chrome" 2>/dev/null || true
    fi
    for pid in $pids; do kill "$pid" 2>/dev/null || true; done
    wait 2>/dev/null || true
}
trap 'cleanup; exit 0' TERM INT
trap cleanup EXIT
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp &
pids="$pids $!"
i=0
until xdpyinfo >/dev/null 2>&1; do
    i=$((i+1))
    [ "$i" -lt 50 ] || exit 1
    sleep 0.2
done
openbox >/dev/null 2>&1 &
pids="$pids $!"
x11vnc -display :99 -localhost -rfbport 5900 -rfbauth /state/vnc.pass -forever -shared -noxdamage -quiet &
pids="$pids $!"
websockify --web /usr/share/novnc 0.0.0.0:6080 127.0.0.1:5900 &
pids="$pids $!"
# Keep Chromium sandbox enabled. Do not work around failures with --no-sandbox.
chromium --user-data-dir=/state/profile --no-first-run --no-default-browser-check about:blank &
chrome=$!
wait "$chrome"
