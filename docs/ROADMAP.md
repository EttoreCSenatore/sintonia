# Roadmap

[Português](ROADMAP.pt-BR.md)

Goal: everything SteelSeries GG + Sonar do for the Arctis Nova 7 on Windows,
plus useful ideas from other headset apps (EasyEffects, G Hub, Synapse,
HeadsetControl, OMEN Gaming Hub) that work with this headset on Linux.

Status: ✅ done · 🔬 done, needs a hardware check · ⏳ next · 📋 planned

## S0 — Foundation (v0.1)
- ✅ Find the headset over hidraw (12 Nova 7 product IDs), no root needed (udev `uaccess`)
- ✅ Battery %, charging, headset on/off
- 🔬 Sidetone, mic volume, mic LED brightness, volume limiter, auto-off timer
- 🔬 Bluetooth on power-up, Bluetooth call behaviour
- 🔬 On-device 10-band EQ + presets (Flat, Bass, Focus, Smiley)
- ✅ Settings saved and re-applied every time the headset turns on
- ✅ `sintonia` CLI (text and `--json`)

## S1 — Sonar mixer (v0.1)
- ✅ Virtual channels: Game, Chat, Media, Aux (PipeWire), Game set as default output
- ✅ ChatMix wheel balances Game ↔ Chat, instantly (events pushed by the headset)
- ✅ App routing rules (Discord → Chat, Spotify → Media, …) and moving live streams
- ✅ Channel volume/mute, kept in sync with the desktop mixer
- ✅ Self-healing: rebuilds channels when the dongle/PipeWire comes back
- ✅ systemd user service, install script

## S2 — Desktop app (v0.2)
- ✅ GTK4 / libadwaita window: Mixer, Headset, Equalizer, Routing pages (Mic page comes with S4)
- ✅ Tray icon (StatusNotifierItem, works on KDE): battery, low-battery icon, open/quit
- ✅ Notifications: low battery (15 %, 5 %), charging done
- 📋 Quick mute and wheel readout in the tray menu; headset on/off notifications

## S3 — Sonar EQ (v0.3)
- ✅ Per-channel parametric EQ (10 bands: peak, shelves, high/low pass, notch, Q) via PipeWire filter-chain, live updates
- ✅ Frequency-response curve, preamp, per-channel on/off
- ✅ Built-in presets (Footsteps, Immersion, Voice clarity, Bass boost, Music), saved user presets, AutoEq / Equalizer APO import and export
- ✅ AutoEq correction curve for the Nova 7 (not in Sonar)
- 📋 Drag the points on the curve; per-game presets switch with S6 profiles

## S4 — Microphone ⏳
- Noise suppression (RNNoise / DeepFilterNet) ≈ Sonar ClearCast AI
- Noise gate, compressor, volume normalisation (AGC), mic EQ
- Virtual "Sintonia Mic" source; mic test (record + playback)
- Noise reduction on incoming Chat audio (Sonar)

## S5 — Spatial and streaming 📋
- Virtual 7.1 surround on Game (HRTF convolver, SOFA files) ≈ Sonar Spatial Audio
- Streamer mode: separate Monitor and Stream mixes with their own volumes (for OBS)

## S6 — Beyond Sonar 📋
- Profiles that switch automatically by running game/app (G Hub, Synapse)
- Auto-ducking: lower Game while someone talks on Chat (Discord-style attenuation)
- Remap the wheel (e.g. Game ↔ Media, or mic monitoring)
- Global hotkeys, Night mode (loudness compressor), crossfeed, bass boost
- Level meters, battery history graph, D-Bus API, KDE Plasma widget

## S7 — Release 📋
- AUR package, release binaries, screenshots, CI
