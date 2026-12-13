#!/usr/bin/env bash
# Build and install Sintonia for the current user. Needs sudo once for the udev rule.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
install -Dm755 target/release/sintoniad "$HOME/.local/bin/sintoniad"
install -Dm755 target/release/sintonia "$HOME/.local/bin/sintonia"
install -Dm755 target/release/sintonia-gui "$HOME/.local/bin/sintonia-gui"
install -Dm644 dist/io.github.EttoreCSenatore.Sintonia.desktop \
  "$HOME/.local/share/applications/io.github.EttoreCSenatore.Sintonia.desktop"
# Tray icon at login (remove ~/.config/autostart/sintonia-gui.desktop to stop it).
install -Dm644 dist/sintonia-gui-autostart.desktop "$HOME/.config/autostart/sintonia-gui.desktop"
install -Dm644 dist/sintoniad.service "$HOME/.config/systemd/user/sintoniad.service"
if [ ! -f /etc/udev/rules.d/70-sintonia.rules ]; then
  sudo install -Dm644 dist/70-sintonia.rules /etc/udev/rules.d/70-sintonia.rules
  sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
fi
systemctl --user daemon-reload
systemctl --user enable sintoniad.service
systemctl --user restart sintoniad.service
pgrep -x sintonia-gui >/dev/null || (setsid sintonia-gui --hidden >/dev/null 2>&1 &)
echo "Sintonia installed. Open it from the app menu or the tray icon, or run: sintonia status"
