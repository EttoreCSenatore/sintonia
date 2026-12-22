#!/usr/bin/env bash
# Build and install (or update) Sintonia for the current user. Needs sudo for
# the udev rule, the first time and whenever the rule changes.
# An update keeps your "Start with the system" and "Start minimized" choices.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
unit="$HOME/.config/systemd/user/sintoniad.service"
rule=/etc/udev/rules.d/70-sintonia.rules
first=yes
[ ! -f "$unit" ] || first=no
install -Dm755 target/release/sintoniad "$HOME/.local/bin/sintoniad"
install -Dm755 target/release/sintonia "$HOME/.local/bin/sintonia"
install -Dm755 target/release/sintonia-gui "$HOME/.local/bin/sintonia-gui"
install -Dm644 dist/io.github.EttoreCSenatore.Sintonia.desktop \
  "$HOME/.local/share/applications/io.github.EttoreCSenatore.Sintonia.desktop"
install -Dm644 dist/sintoniad.service "$unit"
if ! cmp -s dist/70-sintonia.rules "$rule"; then
  sudo install -Dm644 dist/70-sintonia.rules "$rule"
  sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
fi
systemctl --user daemon-reload
if [ "$first" = yes ]; then
  # Start at login: change it later in Settings, or with `sintonia autostart off`.
  install -Dm644 dist/sintonia-gui-autostart.desktop "$HOME/.config/autostart/sintonia-gui.desktop"
  systemctl --user enable sintoniad.service
fi
systemctl --user restart sintoniad.service
if [ "$first" = yes ]; then
  pgrep -x sintonia-gui >/dev/null || (setsid sintonia-gui --hidden >/dev/null 2>&1 &)
  echo "Sintonia installed. Open it from the app menu or the tray icon, or run: sintonia status"
else
  echo "Sintonia updated. If its window or tray icon is open, quit and open it again to finish."
fi
