---
id: roadmap
title: Roadmap
sidebar_position: 9
---

# Roadmap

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
- ✅ GTK4 / libadwaita window: Mixer, Headset, Mic, Equalizer, Routing pages
- ✅ Tray icon (StatusNotifierItem, works on KDE): battery, low-battery icon, open/quit
- ✅ Notifications: low battery (15 %, 5 %), charging done
- ✅ Light/dark theme, app in English and Portuguese, service status in Settings, modelled on [OMEN Space](https://github.com/omenspace/omen-space) (v0.8)
- ✅ Settings: start with the system, start minimized, tray, default devices, battery notifications, About (v0.7)
- 📋 Quick mute and wheel readout in the tray menu; headset on/off notifications

## S3 — Sonar EQ (v0.3)
- ✅ Per-channel parametric EQ (10 bands: peak, shelves, high/low pass, notch, Q) via PipeWire filter-chain, live updates
- ✅ Frequency-response curve, preamp, per-channel on/off
- ✅ Built-in presets (Footsteps, Immersion, Voice clarity, Bass boost, Music), saved user presets, AutoEq / Equalizer APO import and export
- ✅ AutoEq correction curve for the Nova 7 (not in Sonar)
- 📋 Drag the points on the curve; per-game presets switch with S6 profiles

## S4 — Microphone (v0.4)
- ✅ Virtual "Sintonia Mic" source, made the default input (previous one restored on stop)
- ✅ WebRTC noise reduction ≈ Sonar ClearCast, keyboard-click suppression, rumble filter, auto gain (AGC)
- ✅ Output gain and a 10-band parametric mic EQ (same editor and presets as the channels)
- ✅ Mic page with live meters: raw headset mic vs. what others hear
- 📋 Noise gate: PipeWire 1.6's builtin `noisegate` never measures the signal (Level clamped to 0); needs another gate (LV2 plugin or a fixed PipeWire)
- 📋 Compressor; stronger AI noise removal (RNNoise / DeepFilterNet) when installed
- 📋 Mic test (record + playback); noise reduction on incoming Chat audio (Sonar)

## S5 — Spatial and streaming ✅
- ✅ Virtual 7.1 surround on Game (SOFA spatializer, MIT KEMAR HRTF from libmysofa) ≈ Sonar Spatial Audio (v0.5)
- 📋 Choose another HRTF (SOFA file) and speaker angles; surround on other channels
- ✅ Streamer mode: a separate "Sintonia Stream" mix for OBS, own volume and mute per channel and for the mic (v0.6)

## S6 — Beyond Sonar 📋
- Profiles that switch automatically by running game/app (G Hub, Synapse)
- Auto-ducking: lower Game while someone talks on Chat (Discord-style attenuation)
- Remap the wheel (e.g. Game ↔ Media, or mic monitoring)
- Global hotkeys, Night mode (loudness compressor), crossfeed, bass boost
- Level meters, battery history graph, D-Bus API, KDE Plasma widget

## S7 — Release 📋
- ✅ CI, documentation site (pt/en) and screenshots from made-up data (v0.7)
- 📋 AUR package, release binaries
