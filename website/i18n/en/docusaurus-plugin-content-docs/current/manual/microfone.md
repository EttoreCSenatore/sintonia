---
id: microfone
title: Microphone
sidebar_position: 4
---

# Microphone

![The Mic page](/img/screenshots/mic.png)

**Sintonia Mic** is the headset mic, already processed, like Sonar's ClearCast. It becomes the default input while Sintonia runs; the previous input comes back when it stops.

| Option | What it does |
|---|---|
| Noise reduction | removes fans, air conditioning and background noise (WebRTC) |
| Keyboard suppression | softens keyboard clicks |
| Rumble filter | cuts hum and knocks on the desk |
| Auto gain | levels your voice (off by default) |
| Gain | from −12 to +24 dB |
| Mic equalizer | the same editor as the channels, with a "Voice clarity" preset |

The two **meters** show the raw headset mic and what others hear, live.

In your voice app, pick **Sintonia Mic** or **Default** as the input.

## Limitations

There is no noise gate yet: PipeWire 1.6's built-in gate never measures the signal and stays shut. In practice noise reduction already keeps the room silent between words.
