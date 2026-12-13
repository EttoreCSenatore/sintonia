---
id: cli
title: Command line
sidebar_position: 7
---

# Command line

Everything the app does is also in the `sintonia` command. With no arguments it shows the status; `--json` prints JSON.

```bash
sintonia                      # battery, wheel, channels, playing apps
sintonia sidetone medium
sintonia eq bass              # headset EQ; or 10 gains in dB: sintonia eq 3 2 0 0 0 0 0 1 2 3
sintonia volume chat 80
sintonia route firefox media  # send Firefox to Media from now on
sintonia move 396 chat        # move a playing app now
sintonia ceq game preset "Footsteps (FPS)"   # channel EQ; also: show, presets, band, import, export
sintonia mic                  # Sintonia Mic; also: on/off, noise, keyboard, agc, high-pass, gain
sintonia ceq mic preset "Voice clarity"      # the mic has its own EQ
sintonia surround on          # virtual 7.1 on Game
sintonia stream on            # streamer mode; also: volume <channel|mic> <0-150>, mute …
sintonia autostart on         # start with the system
sintonia --help
```

Settings live in `~/.config/sintonia/config.toml`.
