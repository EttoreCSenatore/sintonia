---
id: equalizador
title: Equalizer
sidebar_position: 3
---

# Equalizer

![The Game channel's equalizer](/img/screenshots/eq.png)

Each channel (Game, Chat, Media, Aux) and the [microphone](microfone.md) have a **10-band parametric equalizer**, like Sonar's.

- Band types: peak, low shelf, high shelf, high-pass, low-pass and notch, with frequency, gain and Q.
- **Preamp** to make room when you boost bands.
- The **response curve** is drawn live.
- Each channel's EQ can be turned off without losing its settings.

The page opens on the channel that is playing and marks busy channels with ♪, so it is clear which sound you are changing. Every change, preset switches included, applies at once, **without interrupting** what is playing.

## Presets

- Built in: Footsteps (FPS), Immersion, Voice clarity, Bass boost, Music.
- **Nova 7 correction (AutoEq)**: a curve that corrects the Nova 7's response towards a neutral sound, from the AutoEq project (Rtings measurement).
- **Your presets**: save the current settings under a name; delete them any time.

## Import and export

The **AutoEq / Equalizer APO** text format (`Preamp: … dB` and `Filter: ON PK Fc … Hz Gain … dB Q …` lines) can be imported and exported, in the app or with the [CLI](cli.md).
