---
id: arquitetura
title: Architecture
sidebar_position: 1
---

# Architecture

```mermaid
flowchart LR
  gui[sintonia-gui<br/>window + tray] -- Unix socket JSON --> d
  cli[sintonia<br/>CLI] -- Unix socket JSON --> d
  d[sintoniad<br/>user service] -- hidraw --> hs[(Arctis Nova 7)]
  d -- pw-cli / pactl / pw-link --> pw[PipeWire]
  apps[Apps] --> pw
  pw --> hs
```

## Components

| Crate | Role |
|---|---|
| `sintonia-device` | finds the headset on `hidraw` and speaks the [protocol](protocolo.md) |
| `sintonia-ipc` | shared types (requests, state, EQ, mic, stream, settings) and the socket client |
| `sintonia-audio` | builds the PipeWire graphs: channels, EQ, surround, mic, stream mix |
| `sintoniad` | the service: reads the headset, applies settings, runs the channels and answers on the `$XDG_RUNTIME_DIR/sintonia.sock` socket |
| `sintonia-cli` | the `sintonia` command |
| `sintonia-gui` | GTK 4 + libadwaita, tray icon (StatusNotifierItem) |

The service is the only part that talks to the headset and to PipeWire; the app and the CLI only send requests. Settings live in `~/.config/sintonia/config.toml`.

## Channels and equalizer

Each channel is a `pipewire -c <conf>` process running a filter-chain: apps play into the virtual sink, the chain applies the channel's EQ and plays into the headset. Every band already holds all six filter types (peak, shelves, high-pass, low-pass, notch), with the unused ones neutral. So every EQ change, preset switches included, is just a live `pw-cli set-param`, with no rebuild and no break in the sound. The ChatMix wheel sets the volume of each chain's output, leaving the volume you set in the desktop mixer alone. When the service stops, the channels disappear and the previous default output comes back.

## Surround

With surround on, the Game sink has 8 channels (7.1). Each goes through PipeWire's SOFA spatializer at its speaker angle (front ±30°, sides ±90°, rears ±150°, centre 0°), the results are summed per ear, and the Game EQ runs on each ear. LFE goes to both ears. Turning it on or off rebuilds only the Game channel, keeping its volume and apps. It costs about 10 % of one core while Game is playing.

## Streamer mode

One more filter-chain, with 9 inputs that are not auto-connected. Sintonia links each channel's sink monitor into it; monitors carry the apps' audio **before** the channel volume, wheel, EQ and surround, which is what makes the stream mix independent. Game in 7.1 is folded to stereo. Each input has a live gain, and the result is the "Sintonia Stream" source.

## Microphone

Sintonia Mic is two PipeWire processes. The first runs WebRTC noise reduction on the headset mic (the echo-cancel module, with its echo path unused). The second applies gain and the EQ and provides the "Sintonia Mic" source. Changing a WebRTC option restarts only the first, so apps keep their mic.

## CPU only when someone listens

PipeWire processes, every cycle, each node linked to something that is playing or recording. So Sintonia connects the processed mic and the stream mix only while they are used:

- the link between the two **Sintonia Mic** stages exists only while some app records "Sintonia Mic" (or OBS records the stream with the mic in it); without it, the headset mic and WebRTC stay idle;
- the channel monitors are linked into the **stream mix** only while something records "Sintonia Stream";
- the service follows links live with `pw-link -m`, so the mic starts within about 0.1 s when an app begins recording;
- channel outputs are passive (a channel with no app playing doesn't run), and the mic asks for a 1024-sample quantum instead of WebRTC's 480, which pulled the whole graph down to 256.

With music playing and nothing recording, all PipeWire processes together use about 4 % of one core.

## Recovery

Every ~2 s the service checks that the channels, the mic and the stream mix are up, and rebuilds them when PipeWire or the dongle comes back.
