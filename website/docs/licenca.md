---
id: licenca
title: Licença
sidebar_position: 10
---

# Licença

| O quê | Licença |
|---|---|
| Código (serviço, CLI, app, scripts) | **GNU AGPL-3.0-or-later** (arquivo `LICENSE`) |
| Documentação e imagens do site | **CC BY-SA 4.0** (arquivo `LICENSE-DOCS.md`) |

O nome "Sintonia" e o logotipo não são cobertos pelas licenças acima; veja o [NOTICE](https://github.com/EttoreCSenatore/sintonia/blob/main/NOTICE). O Sintonia é um projeto independente, **sem ligação com a SteelSeries ApS** nem com a HP (OMEN). "SteelSeries", "Arctis", "Sonar" e "OMEN" são marcas dos seus donos e aparecem aqui só para dizer com qual headset o app funciona e quais apps serviram de referência. Para contribuir, veja [CONTRIBUTING](https://github.com/EttoreCSenatore/sintonia/blob/main/CONTRIBUTING.md) e o [Código de Conduta](https://github.com/EttoreCSenatore/sintonia/blob/main/CODE_OF_CONDUCT.md).

## Créditos

| O quê | De onde | Licença |
|---|---|---|
| Preset "Nova 7 correction" | [AutoEq](https://github.com/jaakkopasanen/AutoEq), de Jaakko Pasanen, a partir de uma medição da Rtings | MIT |
| HRTF do surround | MIT KEMAR, distribuído com o [libmysofa](https://github.com/hoene/libmysofa) (lido do sistema, não vem no Sintonia) | — |
| Redução de ruído | WebRTC Audio Processing, pelo PipeWire (do sistema) | BSD-3-Clause |
| Protocolo do headset | o driver do Nova 7 no [HeadsetControl](https://github.com/Sapd/HeadsetControl) como ponto de partida | GPL-3.0 (só consultado) |

As dependências em Rust têm licenças permissivas (MIT, Apache-2.0 e parecidas); o CI confere com o `cargo-deny`.
