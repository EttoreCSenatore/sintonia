#!/usr/bin/env bash
# Integration tests: the real service on a real PipeWire, isolated from yours.
# With bubblewrap it runs without sound cards, the headset, or your session
# (own runtime dir, HOME and D-Bus). In a CI container (no hardware there)
# set SINTONIA_SEM_BWRAP=1.
#   scripts/teste-integracao.sh [dir with sintoniad]
set -euo pipefail
cd "$(dirname "$0")/.."
bin=$(realpath "${1:-target/debug}")
tmp=$(mktemp -d /tmp/sintonia-teste.XXXXXX)
trap 'rm -rf "$tmp"' EXIT
mkdir -m 700 "$tmp/run" "$tmp/home"
# The window test needs a display; without one it is skipped (and says so).
gui=$(cargo test --locked --no-run -p sintonia-gui --message-format=json 2>/dev/null |
  python3 -I -c 'import json,sys
for l in sys.stdin:
    d=json.loads(l)
    if d.get("executable") and d["profile"]["test"] and d["target"]["name"]=="sintonia-gui": print(d["executable"])')
wayland=${WAYLAND_DISPLAY:-}
[ -z "$wayland" ] || [ "${wayland#/}" != "$wayland" ] || wayland="$XDG_RUNTIME_DIR/$wayland"
env=(HOME="$tmp/home" XDG_RUNTIME_DIR="$tmp/run" WAYLAND_DISPLAY="$wayland"
  SINTONIA_ISOLATED=1 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none GDK_DEBUG=no-portals)
box=()
if [ -z "${SINTONIA_SEM_BWRAP:-}" ]; then
  # --dev: a minimal /dev, so no /dev/snd and no /dev/hidraw*.
  box=(bwrap --bind / / --dev /dev --tmpfs /sys/class/hidraw --die-with-parent --unshare-pid --proc /proc)
fi
"${box[@]}" env -u PULSE_SERVER -u PIPEWIRE_REMOTE -u DBUS_SESSION_BUS_ADDRESS \
  -u XDG_CONFIG_HOME -u XDG_STATE_HOME "${env[@]}" \
  dbus-run-session -- python3 -I scripts/teste-integracao.py "$bin" "$gui"
