---
id: instalacao
title: Installation
sidebar_position: 2
---

# Installation

## Requirements

- Linux with **PipeWire** and `pipewire-pulse` (it provides `pactl`)
- **GTK 4.18** and **libadwaita 1.7** or newer
- **Rust** (2024 edition) to build
- `notify-send` (libnotify) for battery notifications
- For surround: the `libmysofa` HRTF file (package `libmysofa` or `libmysofa-data`)

On Arch / CachyOS:

```bash
sudo pacman -S --needed rust gtk4 libadwaita pipewire-pulse libnotify libmysofa
```

## Install

```bash
git clone https://github.com/EttoreCSenatore/sintonia
cd sintonia
./dist/install.sh
```

The script:

1. builds Sintonia and installs `sintoniad`, `sintonia` and `sintonia-gui` in `~/.local/bin`;
2. adds a udev rule (asks for `sudo` once) that gives the logged-in user access to the headset, so no root is needed afterwards;
3. installs and enables the `sintoniad` user service;
4. adds Sintonia to the app menu and starts the tray icon at login.

To not start with the system, turn off **Settings → General → Start with the system** or run `sintonia autostart off`.

## First use

Open **Sintonia** from the app menu or click the tray icon. In your voice app (Discord, TeamSpeak…), pick **Sintonia Chat** as the output and **Sintonia Mic** (or Default) as the input.

## Update

```bash
git pull
./dist/install.sh
```

The script restarts the service (sound stops for a moment) and keeps your **Start with the system** and **Start minimized** choices. Then quit Sintonia from the tray and open it again to get the new window.

## Uninstall

```bash
sintonia autostart off
systemctl --user disable --now sintoniad
rm ~/.local/bin/sintonia ~/.local/bin/sintoniad ~/.local/bin/sintonia-gui
rm ~/.local/share/applications/io.github.EttoreCSenatore.Sintonia.desktop
sudo rm /etc/udev/rules.d/70-sintonia.rules
```

Settings live in `~/.config/sintonia/config.toml`; delete the folder to remove them too.
