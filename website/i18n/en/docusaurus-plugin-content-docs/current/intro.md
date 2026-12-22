---
id: intro
title: Overview
slug: /intro
sidebar_position: 1
---

# Sintonia

**Sintonia** is a Linux app for the **SteelSeries Arctis Nova 7** wireless headset, which has no official Linux software. It does what SteelSeries GG and Sonar do on Windows, and a bit more. It is written in Rust, uses PipeWire for audio and is free software (AGPL-3.0-or-later).

> Sintonia is an independent project, **not affiliated with SteelSeries**.

![The Mixer page](/img/screenshots/mixer.png)

## What it does (v0.8)

| Feature | Where |
|---|---|
| Battery, charging, headset on/off, tray icon with notifications | [Headset](manual/headset.md) |
| Sidetone, mic volume and LED, volume limiter, auto-off, Bluetooth options, the headset's own 10-band EQ | [Headset](manual/headset.md) |
| Virtual channels **Game, Chat, Media and Aux**, with volume and mute, and the **ChatMix** wheel | [Mixer](manual/mixer.md) |
| Rules that send each app to its channel (Discord → Chat, Spotify → Media…) | [Routing](manual/roteamento.md) |
| **Parametric equalizer** on every channel, with presets, AutoEq import and a Nova 7 correction curve | [Equalizer](manual/equalizador.md) |
| **Sintonia Mic**: noise reduction, keyboard suppression, gain and a mic EQ | [Microphone](manual/microfone.md) |
| **Virtual 7.1 surround** on the Game channel | [Mixer](manual/mixer.md#spatial-audio) |
| **Streamer mode**: a separate mix for OBS | [Mixer](manual/mixer.md#streamer-mode) |
| Start with the system, default devices, notifications | [Settings](manual/configuracoes.md) |
| Everything from the command line too | [CLI](manual/cli.md) |

## How it is built

A user service, `sintoniad`, talks to the headset over `hidraw` and builds the channels in PipeWire. The window app (`sintonia-gui`) and the command line (`sintonia`) only talk to that service. See [Architecture](tecnico/arquitetura.md).

## Supported headsets

Arctis Nova 7, 7X, 7X v2, Nova 7 Wireless Gen 2, and the Diablo IV and WoW editions. Tested on the Nova 7 (USB `1038:22a1`, firmware 2.31).
