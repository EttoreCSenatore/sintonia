---
id: equalizador
title: Equalizador
sidebar_position: 3
---

# Equalizador

![O equalizador do canal Game](/img/screenshots/pt/eq.png)

Cada canal (Game, Chat, Media, Aux) e o [microfone](microfone.md) têm um **equalizador paramétrico de 10 bandas**, como o do Sonar.

- Tipos de banda: pico, prateleira de graves, prateleira de agudos, passa-altas, passa-baixas e notch, com frequência, ganho e Q.
- **Preamp** para compensar quando você aumenta bandas.
- A **curva de resposta** é desenhada ao vivo.
- Cada canal pode ser ligado ou desligado sem perder o ajuste.

A página abre no canal que está tocando e marca com ♪ os canais ocupados, então fica claro qual som você está mudando. Toda mudança, inclusive trocar de preset, vale na hora, **sem interromper** o que está tocando.

## Presets

- Prontos: Footsteps (FPS), Immersion, Voice clarity, Bass boost, Music.
- **Nova 7 correction (AutoEq)**: uma curva que corrige a resposta do Nova 7 para um som mais neutro, do projeto AutoEq (medição da Rtings).
- **Seus presets**: salve o ajuste atual com um nome; apague quando quiser.

## Importar e exportar

O formato de texto do **AutoEq / Equalizer APO** (`Preamp: … dB` e linhas `Filter: ON PK Fc … Hz Gain … dB Q …`) pode ser importado e exportado, pelo app ou pela [CLI](cli.md).
