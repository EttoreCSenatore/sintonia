# Protocolo USB do Arctis Nova 7

[English](PROTOCOL.md)

Fontes: o driver do Nova 7 no HeadsetControl, mais capturas de um Nova 7 (PID `22a1`, firmware `2.31`).

O dongle expõe áudio USB (interfaces 0-2) e três interfaces HID:

| Interface | Usage page | Uso |
|---|---|---|
| 3 | `0xffc0` do fabricante, 64 bytes entrada/saída | **controle**: todos os comandos abaixo |
| 4 | Consumer control | volume +/−, mudo, play/pause (o kernel cuida) |
| 5 | `0xff00` do fabricante, 64 bytes entrada/saída | **eventos**: o headset avisa sozinho quando a roda ChatMix gira |

Os comandos são relatórios de saída de 64 bytes na interface 3. No hidraw, o
primeiro byte escrito é o número do relatório `0x00`, depois os bytes do comando, completados com zeros.

| Comando | Bytes | Valores |
|---|---|---|
| Pedido de status | `b0` | resposta abaixo |
| Sidetone | `39 vv` | 0-3 |
| Volume do mic | `37 vv` | 0-7 |
| Brilho do LED do mic | `ae vv` | 0-3 |
| Limitador de volume | `3a vv` | 0/1 |
| Desligamento automático | `a3 mm` | minutos, 0 = nunca |
| Bluetooth ao ligar | `b2 vv` e depois salvar `06 09` | 0/1 |
| Ação em chamada Bluetooth | `b3 vv` | 0 nada, 1 −12 dB, 2 silencia o jogo |
| Equalizador | `33 b0..b9 00` | `0x14` = 0 dB, 1 dB por passo, `0x0a`..`0x1e` |

Resposta de status (`b0`), conferida no headset:

| Byte | Significado | Exemplo |
|---|---|---|
| 0 | `b0` | `b0` |
| 1 | desconhecido | `03` |
| 2 | bateria (0-100, ou 0-4 em PIDs antigos) | `64` = 100 % |
| 3 | 0 = headset desligado, 1/2 = carregando, 3 = na bateria | `03` (visto `01`, `02` carregando) |
| 4 | ChatMix volume do jogo 0-100 | `64` |
| 5 | ChatMix volume do chat 0-100 | `64` |

Eventos do ChatMix (interface 5, conferido no headset): enquanto a roda gira o
headset envia `45 gg cc` a cada ~100 ms, com o volume do jogo `gg` e do chat `cc`
0-100. Centro = `64 64`; girando para o chat o valor do jogo cai, e vice-versa.
A resposta `b0` traz os mesmos valores e às vezes também chega pela interface 5.

Em aberto: o passo do EQ é 1 dB ou 0,5 dB? As configurações não podem ser
lidas de volta (a resposta a `20` é `20 07 00…`), por isso o Sintonia as guarda.
