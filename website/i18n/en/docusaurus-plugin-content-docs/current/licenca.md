---
id: licenca
title: Licence
sidebar_position: 10
---

# Licence

| What | Licence |
|---|---|
| Code (service, CLI, app, scripts) | **GNU AGPL-3.0-or-later** (`LICENSE` file) |
| Documentation and site images | **CC BY-SA 4.0** (`LICENSE-DOCS.md` file) |

The "Sintonia" name and logo are not covered by the licences above; see [NOTICE](https://github.com/EttoreCSenatore/sintonia/blob/main/NOTICE). Sintonia is an independent project, **not affiliated with SteelSeries ApS** or with HP (OMEN). "SteelSeries", "Arctis", "Sonar" and "OMEN" are trademarks of their owners and appear here only to say which headset the app works with and which apps served as a reference. To contribute, see [CONTRIBUTING](https://github.com/EttoreCSenatore/sintonia/blob/main/CONTRIBUTING.md) and the [Code of Conduct](https://github.com/EttoreCSenatore/sintonia/blob/main/CODE_OF_CONDUCT.md).

## Credits

| What | From | Licence |
|---|---|---|
| "Nova 7 correction" preset | [AutoEq](https://github.com/jaakkopasanen/AutoEq), by Jaakko Pasanen, from a Rtings measurement | MIT |
| Surround HRTF | MIT KEMAR, shipped with [libmysofa](https://github.com/hoene/libmysofa) (read from the system, not shipped with Sintonia) | — |
| Noise reduction | WebRTC Audio Processing, through PipeWire (from the system) | BSD-3-Clause |
| Headset protocol | the Nova 7 driver in [HeadsetControl](https://github.com/Sapd/HeadsetControl) as a starting point | GPL-3.0 (only consulted) |

The Rust dependencies use permissive licences (MIT, Apache-2.0 and similar); CI checks them with `cargo-deny`.
