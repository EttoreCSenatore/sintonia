---
id: configuracoes
title: Settings
sidebar_position: 6
---

# Settings

App settings open from the **gear** at the top of the window, with **Ctrl+,** or from **Settings…** in the tray menu. They are laid out like [OMEN Space](https://github.com/omenspace/omen-space)'s: sections in tabs, with appearance and language first and the service status in view.

![Settings → General](/img/screenshots/settings.png)

## General

| Option | Default | What it does |
|---|---|---|
| Theme | auto | auto follows the desktop; or always light, or always dark |
| Language | system | English or Portuguese (Brazil); changes right away in the window, tray and notifications |
| Start with the system | on | starts the `sintoniad` service and the tray icon at login |
| Start minimized | on | only the tray icon appears at login, not the window |
| Keep running in the tray | on | closing the window leaves Sintonia in the tray; quit from the tray menu |

**Service status** shows whether `sintoniad` is running. If it stops or hangs, a **Start** button appears, and the options that depend on it are locked until it is back.

Theme and language are kept in `~/.config/sintonia/window.json`. Channel names, built-in preset names and the command line stay in English.

"Start with the system" is the same as `sintonia autostart on|off`: it enables the systemd user service and writes `~/.config/autostart/sintonia-gui.desktop`.

## Audio

| Option | Default | What it does |
|---|---|---|
| Sintonia Game as default output | on | apps that use the default output play on Game |
| Sintonia Mic as default input | on | apps that use the default input get the processed mic |

When you turn one off, the default output goes back to the headset and the input to the previous one (or the headset mic).

## Notifications

| Option | Default |
|---|---|
| Low battery | on, warns at 15 % and again at 5 %, and when the headset turns on already below the level |
| Warn at | 15 % (5 to 50 %) |
| Fully charged | on |

## About

App version (and the service's, if it differs: restart the service after updating), connected headset, licence, links to this documentation, the code and the issue tracker on GitHub, and credits.

![Settings → About](/img/screenshots/settings-about.png)
