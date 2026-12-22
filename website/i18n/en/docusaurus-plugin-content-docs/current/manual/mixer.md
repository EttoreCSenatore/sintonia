---
id: mixer
title: Mixer
sidebar_position: 1
---

# Mixer

![The Mixer page](/img/screenshots/mixer.png)

## Channels

Sintonia creates four virtual outputs, like Sonar: **Game**, **Chat**, **Media** and **Aux**. Each app plays into one of them, and each has its own volume, mute and [equalizer](equalizador.md). **Sintonia Game** becomes the default output while Sintonia runs (you can turn that off in [Settings](configuracoes.md)).

## ChatMix

The headset's wheel balances Game and Chat: turning it towards Chat lowers Game, and the reverse. Sintonia gets the wheel's events instantly and shows its position at the top of the page. The volumes you set in the desktop mixer are left alone.

## Playing now

Lists the apps that are playing and their channel. Pick another channel to move an app now; **Always** creates a [rule](roteamento.md) for it. **Outside Sintonia** marks an app playing on another output.

## Spatial audio

**Virtual 7.1 surround on Game**: games that output 7.1 are placed around your head with an HRTF (MIT KEMAR, shipped with libmysofa), so you can tell whether a sound came from the front or behind. Stereo games sound wider. The Game EQ still applies. Turning it on or off restarts only the Game channel for under a second. In the game, pick **7.1** output (or "headphones" with the game's surround off, if it has its own HRTF).

## Streamer mode

A second mix, **Sintonia Stream**, for OBS. In OBS, add an **Audio Input Capture** of "Sintonia Stream". Each channel and the mic have their own volume and mute in the stream, separate from yours. Your headphone EQ, surround and the ChatMix wheel don't reach the stream. The mic starts **muted** in the stream, so nothing leaks by accident.
