---
id: intro
title: Visão geral
slug: /intro
sidebar_position: 1
---

# Sintonia

O **Sintonia** é um app para Linux que controla o headset sem fio **SteelSeries Arctis Nova 7**, que não tem software oficial no Linux. Ele faz o que o SteelSeries GG e o Sonar fazem no Windows, e um pouco mais. É escrito em Rust, usa o PipeWire para o áudio e é software livre (AGPL-3.0-or-later).

> O Sintonia é um projeto independente, **sem ligação com a SteelSeries**.

![A página Mixer](/img/screenshots/pt/mixer.png)

## O que ele faz (v0.8)

| Recurso | Onde |
|---|---|
| Bateria, carregamento, headset ligado/desligado, ícone na bandeja com avisos | [Headset](manual/headset.md) |
| Sidetone, volume e LED do microfone, limitador de volume, desligamento automático, opções de Bluetooth, EQ de 10 bandas do próprio headset | [Headset](manual/headset.md) |
| Canais virtuais **Game, Chat, Media e Aux**, com volume e mudo, e a roda **ChatMix** | [Mixer](manual/mixer.md) |
| Regras que mandam cada app para o seu canal (Discord → Chat, Spotify → Media…) | [Roteamento](manual/roteamento.md) |
| **Equalizador paramétrico** em cada canal, com presets, importação do AutoEq e curva de correção do Nova 7 | [Equalizador](manual/equalizador.md) |
| **Sintonia Mic**: redução de ruído, supressão do teclado, ganho e EQ do microfone | [Microfone](manual/microfone.md) |
| **Surround 7.1 virtual** no canal Game | [Mixer](manual/mixer.md#áudio-espacial) |
| **Modo streamer**: uma mixagem separada para o OBS | [Mixer](manual/mixer.md#modo-streamer) |
| Iniciar com o sistema, dispositivos padrão, avisos | [Configurações](manual/configuracoes.md) |
| Tudo também pela linha de comando | [CLI](manual/cli.md) |

## Como é por dentro

Um serviço de usuário, `sintoniad`, fala com o headset pelo `hidraw` e monta os canais no PipeWire. O app da janela (`sintonia-gui`) e a linha de comando (`sintonia`) só conversam com esse serviço. Veja [Arquitetura](tecnico/arquitetura.md).

## Headsets suportados

Arctis Nova 7, 7X, 7X v2, Nova 7 Wireless Gen 2 e as edições Diablo IV e WoW. Testado no Nova 7 (USB `1038:22a1`, firmware 2.31).
