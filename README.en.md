# Sintonia

[Português](README.md) · [Documentation](https://ettorecsenatore.github.io/sintonia/en/)

A Linux app for the **SteelSeries Arctis Nova 7** wireless headset, which has no official Linux software. It does what SteelSeries GG and Sonar do on Windows, and a bit more. Written in Rust, with audio through PipeWire. Free software (AGPL-3.0-or-later), not affiliated with SteelSeries.

**State:** v0.8.0, tested on the Nova 7 (`1038:22a1`, firmware 2.31) with PipeWire 1.6 on KDE Plasma.

![The Mixer page](website/static/img/screenshots/mixer.png)

## What it does

- **Mixer** with Game, Chat, Media and Aux channels, volume and mute per channel, rules that send each app to its channel, and the headset's **ChatMix wheel** working
- **Parametric equalizer**, 10 bands on every channel, with a live curve, presets, AutoEq import and a Nova 7 correction curve; switching presets never interrupts the sound
- **Sintonia Mic**: noise reduction, keyboard suppression, rumble filter, gain and a mic EQ, with live meters
- **Virtual 7.1 surround** on Game (MIT KEMAR HRTF)
- **Streamer mode**: a separate mix, Sintonia Stream, for OBS
- **Headset**: battery, sidetone, mic volume and LED, limiter, auto-off, Bluetooth, the headset's own EQ
- **Settings** modelled on [OMEN Space](https://github.com/omenspace/omen-space): theme, language (English and Portuguese), service status, start with the system, tray, default devices, battery notifications
- A tray icon and a **CLI** (`sintonia`) with everything

## Install

Needs Rust, GTK 4.18+, libadwaita 1.7+, PipeWire with `pipewire-pulse`, `notify-send` and (for surround) `libmysofa`.

```bash
git clone https://github.com/EttoreCSenatore/sintonia
cd sintonia
./dist/install.sh
```

Details in [Installation](https://ettorecsenatore.github.io/sintonia/en/docs/instalacao). In your voice app, pick **Sintonia Chat** as the output and **Sintonia Mic** as the input.

## Documentation

[ettorecsenatore.github.io/sintonia/en](https://ettorecsenatore.github.io/sintonia/en/), in English and Portuguese: a manual for every page, the CLI, architecture, the USB protocol and the roadmap.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Security problems: private reporting, see [SECURITY.md](SECURITY.md).

## Licence

Code: [AGPL-3.0-or-later](LICENSE). Docs: [CC BY-SA 4.0](LICENSE-DOCS.md). Credits and trademarks: [NOTICE](NOTICE). The Nova 7 correction preset comes from [AutoEq](https://github.com/jaakkopasanen/AutoEq) (MIT).
