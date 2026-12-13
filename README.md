# Sintonia

[Português](README.pt-BR.md)

Linux control app for the **SteelSeries Arctis Nova 7** wireless headset, which
has no official Linux software. Sintonia aims to do what SteelSeries GG and
Sonar do on Windows, and then some. Written in Rust, licensed AGPL-3.0.

## What works today (v0.6)
- Battery level, charging state, headset on/off
- Headset settings: sidetone, mic volume, mic LED, volume limiter, auto-off,
  Bluetooth options, on-device 10-band EQ with presets. They are saved and
  re-applied whenever the headset turns on.
- Sonar-style virtual outputs **Game, Chat, Media, Aux**, with per-channel volume
  and mute, automatic app routing (Discord → Chat, Spotify → Media, …)
- The **ChatMix wheel** balances Game and Chat, like on Windows
- **Desktop app** (GTK4 / libadwaita) with Mixer, Headset, Mic, Equalizer and
  Routing pages, plus a **tray icon** with battery and wheel status
- Notifications for low battery (15 % and 5 %) and a finished charge
- **Parametric EQ on every channel**, like Sonar's: 10 bands (peak, shelves,
  high/low pass, notch), preamp, live frequency-response curve, built-in presets
  (Footsteps, Voice clarity, Bass boost…), your own presets, and AutoEq /
  Equalizer APO import and export. Includes a **correction curve for the Nova 7**
  from AutoEq.
- **Sintonia Mic**, like Sonar's ClearCast: your headset mic with noise
  reduction, keyboard-click suppression, rumble filter, optional auto gain, output
  gain and its own parametric EQ. It becomes the default input; live level meters
  show the raw mic next to what others hear.
- **Virtual 7.1 surround** on the Game channel, like Sonar's Spatial Audio: games
  that output 7.1 are placed around your head with an HRTF (MIT KEMAR, shipped
  with libmysofa), so you can tell front from back. Your Game EQ still applies.
- **Streamer mode**, like Sonar's: a second mix, **Sintonia Stream**, for OBS,
  with its own volume and mute for each channel and for the mic. Your own
  volumes, the wheel, your headphone EQ and surround don't reach the stream.

| Mixer | Headset |
|---|---|
| ![Mixer](docs/screenshots/mixer.png) | ![Headset](docs/screenshots/headset.png) |
| **Mic** | **Equalizer** |
| ![Mic](docs/screenshots/mic.png) | ![Equalizer](docs/screenshots/eq.png) |
| **Routing** | |
| ![Routing](docs/screenshots/routing.png) | |

See [docs/ROADMAP.md](docs/ROADMAP.md) for what comes next: auto profiles and more.

## Install
Needs Rust, GTK 4 and libadwaita, PipeWire with `pipewire-pulse` (for `pactl`),
`pw-loopback`, and `notify-send` (libnotify) for notifications.

```bash
./dist/install.sh
```

The script builds Sintonia, installs it in `~/.local/bin`, adds a udev rule
(asks for sudo once) that gives the logged-in user access to the headset, and
starts the `sintoniad` user service. It also adds Sintonia to the app menu and
starts the tray icon at login (delete `~/.config/autostart/sintonia-gui.desktop`
if you don't want that).

## Use
Open **Sintonia** from the app menu or click the tray icon. Closing the window
keeps the tray icon; quit from its menu. Each channel has its own EQ: the
Equalizer page opens on the channel that is playing, marks busy channels with ♪,
and tells you which apps are on which channel. The same controls are in the CLI:

```bash
sintonia                      # status: battery, wheel, channels, streams
sintonia sidetone medium
sintonia eq bass              # or 10 gains in dB: sintonia eq 3 2 0 0 0 0 0 1 2 3
sintonia volume chat 80
sintonia route firefox media  # send Firefox to the Media channel from now on
sintonia ceq game preset "Footsteps (FPS)"   # channel EQ; also: show, presets, band, import, export
sintonia move 396 chat        # move one playing stream now
sintonia mic                  # Sintonia Mic: show; also on/off, noise, keyboard, agc, high-pass, gain
sintonia ceq mic preset "Voice clarity"      # the mic has its own EQ
sintonia surround on          # virtual 7.1 on Game
sintonia stream on            # streamer mode; also: volume <channel|mic> <0-150>, mute …
sintonia autostart on         # start the service and tray icon at login (also on the Headset page)
sintonia --help
```

In your voice app (Discord, TeamSpeak…), pick **Sintonia Chat** as the output and
**Sintonia Mic** (or Default) as the input.
Settings are in `~/.config/sintonia/config.toml`.

## How it works
`sintoniad` talks to the headset over hidraw ([protocol](docs/PROTOCOL.md)) and
creates one PipeWire filter-chain per channel: apps play into the virtual sink,
the chain applies the channel's EQ and plays into the headset. Every band holds
all six filter types, with the unused ones set to pass audio through unchanged, so
every EQ change (presets included) applies live, without interrupting playback. The wheel sets the volume of each chain's output, so the channel volumes you set in your desktop mixer are left alone.
When the daemon stops, the channels disappear and your previous default output
comes back.

With surround on, the Game sink has 8 channels (7.1). Each one goes through
PipeWire's SOFA spatializer at its speaker angle (front ±30°, sides ±90°, rear
±150°), the results are mixed per ear, and the Game EQ runs on each ear. Turning
it on or off rebuilds only the Game channel (under a second), keeping its volume
and apps. It costs about 10 % of one CPU core while Game is playing.

Streamer mode is one more filter-chain. Sintonia links each channel's sink
monitor into it; monitors carry the apps' audio before the channel volume,
wheel, EQ and surround, which is what makes the stream mix independent. Game in
7.1 is folded to stereo (sides and rears to their side, centre to both). Each
input has a live gain, and the result is the "Sintonia Stream" source.

Sintonia Mic is two PipeWire processes. The first runs WebRTC noise reduction on
the headset mic (the echo-cancel module, with its speaker-echo path unused); the
second applies gain and the mic EQ and provides the "Sintonia Mic" source.
Changing a WebRTC option restarts only the first, so apps keep their mic.
There is no noise gate yet: PipeWire 1.6's built-in gate never measures the
signal (its Level input is clamped to 0), and noise reduction already silences
the room between words.

## Credits
The Nova 7 correction preset comes from [AutoEq](https://github.com/jaakkopasanen/AutoEq)
(MIT licence, © Jaakko Pasanen), based on a Rtings measurement.

## Supported headsets
Arctis Nova 7, 7X, 7x v2, Nova 7 Wireless Gen 2, Diablo IV and WoW editions
(USB IDs in `dist/70-sintonia.rules`). Tested on the Nova 7 `1038:22a1`.

## Licence
AGPL-3.0-or-later. Not affiliated with SteelSeries.
