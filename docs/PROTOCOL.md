# Arctis Nova 7 USB protocol

[Português](PROTOCOL.pt-BR.md)

Sources: the HeadsetControl Nova 7 driver, plus captures from a Nova 7 (PID `22a1`, firmware `2.31`).

The dongle exposes USB audio (interfaces 0-2) and three HID interfaces:

| Interface | Usage page | Use |
|---|---|---|
| 3 | `0xffc0` vendor, 64-byte in/out | **control**: all commands below |
| 4 | Consumer control | volume up/down, mute, play/pause (handled by the kernel) |
| 5 | `0xff00` vendor, 64-byte in/out | **events**: the headset pushes ChatMix wheel changes |

Commands are 64-byte output reports on interface 3. On hidraw, the first byte
written is the report number `0x00`, then the command bytes, zero-padded.

| Command | Bytes | Values |
|---|---|---|
| Status request | `b0` | reply below |
| Sidetone | `39 vv` | 0-3 |
| Mic volume | `37 vv` | 0-7 |
| Mic LED brightness | `ae vv` | 0-3 |
| Volume limiter | `3a vv` | 0/1 |
| Auto-off | `a3 mm` | minutes, 0 = never |
| Bluetooth on power-up | `b2 vv` then save `06 09` | 0/1 |
| Bluetooth call action | `b3 vv` | 0 nothing, 1 −12 dB, 2 mute game |
| Equalizer | `33 b0..b9 00` | `0x14` = 0 dB, 1 dB per step, `0x0a`..`0x1e` |

Status reply (`b0`), verified on hardware:

| Byte | Meaning | Sample |
|---|---|---|
| 0 | `b0` | `b0` |
| 1 | unknown | `03` |
| 2 | battery (0-100, or 0-4 on older PIDs) | `64` = 100 % |
| 3 | 0 = headset off, 1/2 = charging, 3 = on battery | `03` (seen `01`, `02` while charging) |
| 4 | ChatMix game volume 0-100 | `64` |
| 5 | ChatMix chat volume 0-100 | `64` |

ChatMix events (interface 5, verified on hardware): while the wheel moves the
headset sends `45 gg cc` about every 100 ms, with game `gg` and chat `cc` volume
0-100. Centred = `64 64`; towards chat the game value drops, and the reverse.
The `b0` reply carries the same values, and sometimes also arrives on interface 5.

Open questions: is the EQ step 1 dB or 0.5 dB? Settings
cannot be read back (reply to `20` is `20 07 00…`), so Sintonia stores them.
