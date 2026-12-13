#!/usr/bin/env bash
# Build and install Sintonia for the current user. Needs sudo once for the udev rule.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
install -Dm755 target/release/sintoniad "$HOME/.local/bin/sintoniad"
install -Dm755 target/release/sintonia "$HOME/.local/bin/sintonia"
install -Dm644 dist/sintoniad.service "$HOME/.config/systemd/user/sintoniad.service"
if [ ! -f /etc/udev/rules.d/70-sintonia.rules ]; then
  sudo install -Dm644 dist/70-sintonia.rules /etc/udev/rules.d/70-sintonia.rules
  sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
fi
systemctl --user daemon-reload
systemctl --user enable --now sintoniad.service
echo "Sintonia installed. Try: sintonia status"
