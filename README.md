# Sintonia

[Português](README.pt-BR.md)

Linux control app for the **SteelSeries Arctis Nova 7** wireless headset, which
has no official Linux software. Sintonia aims to do what SteelSeries GG and
Sonar do on Windows, and then some. Written in Rust, licensed AGPL-3.0.

## What works today (v0.1)
- Battery level, charging state, headset on/off
- Headset settings: sidetone, mic volume, mic LED, volume limiter, auto-off,
  Bluetooth options, on-device 10-band EQ with presets. They are saved and
  re-applied whenever the headset turns on.
- Sonar-style virtual outputs **Game, Chat, Media, Aux**, with per-channel volume
  and mute, automatic app routing (Discord → Chat, Spotify → Media, …)
- The **ChatMix wheel** balances Game and Chat (under test, see the roadmap)

See [docs/ROADMAP.md](docs/ROADMAP.md) for what comes next: desktop app and tray,
parametric EQ, mic noise suppression, virtual surround, streamer mode, auto profiles.

## Install
Needs Rust, PipeWire with `pipewire-pulse` (for `pactl`) and `pw-loopback`.

```bash
./dist/install.sh
```

The script builds Sintonia, installs it in `~/.local/bin`, adds a udev rule
(asks for sudo once) that gives the logged-in user access to the headset, and
starts the `sintoniad` user service.

## Use
```bash
sintonia                      # status: battery, wheel, channels, streams
sintonia sidetone medium
sintonia eq bass              # or 10 gains in dB: sintonia eq 3 2 0 0 0 0 0 1 2 3
sintonia volume chat 80
sintonia route firefox media  # send Firefox to the Media channel from now on
sintonia move 396 chat        # move one playing stream now
sintonia --help
```

In your voice app (Discord, TeamSpeak…), pick **Sintonia Chat** as the output.
Settings are in `~/.config/sintonia/config.toml`.

## How it works
`sintoniad` talks to the headset over hidraw ([protocol](docs/PROTOCOL.md)) and
creates one PipeWire loopback per channel: apps play into the virtual sink, and
the loopback plays into the headset. The wheel sets the volume of each loopback's
output, so the channel volumes you set in your desktop mixer are left alone.
When the daemon stops, the channels disappear and your previous default output
comes back.

## Supported headsets
Arctis Nova 7, 7X, 7x v2, Nova 7 Wireless Gen 2, Diablo IV and WoW editions
(USB IDs in `dist/70-sintonia.rules`). Tested on the Nova 7 `1038:22a1`.

## Licence
AGPL-3.0-or-later. Not affiliated with SteelSeries.
