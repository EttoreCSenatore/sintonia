---
id: protocolo
title: Protocolo USB
sidebar_position: 2
---

# Protocolo USB do Arctis Nova 7

Fontes: o driver do Nova 7 no HeadsetControl, mais capturas de um Nova 7 (PID `22a1`, firmware `2.31`).

O dongle expõe áudio USB (interfaces 0 a 2) e três interfaces HID:

| Interface | Página de uso | Uso |
|---|---|---|
| 3 | `0xffc0` do fabricante, 64 bytes entrada/saída | **controle**: todos os comandos abaixo |
| 4 | Consumer control | volume, mudo, play/pause (o kernel cuida) |
| 5 | `0xff00` do fabricante, 64 bytes entrada/saída | **eventos**: o headset envia as mudanças da roda ChatMix |

Os comandos são relatórios de saída de 64 bytes na interface 3. No `hidraw`, o primeiro byte escrito é o número do relatório `0x00`, depois os bytes do comando, completados com zeros.

| Comando | Bytes | Valores |
|---|---|---|
| Pedido de estado | `b0` | resposta abaixo |
| Sidetone | `39 vv` | 0 a 3 |
| Volume do microfone | `37 vv` | 0 a 7 |
| Brilho do LED do microfone | `ae vv` | 0 a 3 |
| Limitador de volume | `3a vv` | 0/1 |
| Desligar sozinho | `a3 mm` | minutos, 0 = nunca |
| Bluetooth ao ligar | `b2 vv` e depois salvar `06 09` | 0/1 |
| Chamada no Bluetooth | `b3 vv` | 0 nada, 1 −12 dB, 2 silencia o jogo |
| Equalizador | `33 b0..b9 00` | `0x14` = 0 dB, 1 dB por passo, `0x0a` a `0x1e` |

Resposta de estado (`b0`), conferida no hardware:

| Byte | Significado | Exemplo |
|---|---|---|
| 0 | `b0` | `b0` |
| 1 | desconhecido | `03` |
| 2 | bateria (0 a 100, ou 0 a 4 em PIDs antigos) | `64` = 100 % |
| 3 | 0 = headset desligado, 1/2 = carregando, 3 = na bateria | `03` |
| 4 | volume do jogo na ChatMix, 0 a 100 | `64` |
| 5 | volume do chat na ChatMix, 0 a 100 | `64` |

Eventos da ChatMix (interface 5, conferidos no hardware): enquanto a roda gira, o headset envia `45 gg cc` a cada ~100 ms, com o volume do jogo `gg` e do chat `cc` de 0 a 100. No centro, `64 64`; girando para o chat o valor do jogo cai, e o contrário.

Questões em aberto: o passo do EQ é 1 dB ou 0,5 dB? As configurações não podem ser lidas de volta (a resposta a `20` é `20 07 00…`), por isso o Sintonia as guarda.

O acesso sem root vem da regra do udev `dist/70-sintonia.rules` (`TAG+="uaccess"`), que dá ao usuário logado acesso ao `hidraw` do headset.
