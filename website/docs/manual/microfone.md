---
id: microfone
title: Microfone
sidebar_position: 4
---

# Microfone

![A página Microfone](/img/screenshots/pt/mic.png)

O **Sintonia Mic** é o microfone do headset já tratado, como o ClearCast do Sonar. Ele vira a entrada padrão enquanto o Sintonia roda; a entrada anterior volta quando ele para.

| Opção | O que faz |
|---|---|
| Redução de ruído | tira ventilador, ar-condicionado e barulho de fundo (WebRTC) |
| Supressão do teclado | abafa os cliques do teclado |
| Filtro de graves | corta ronco e batidas na mesa |
| Ganho automático | nivela a sua voz (desligado por padrão) |
| Ganho | de −12 a +24 dB |
| Equalizador do microfone | o mesmo editor dos canais, com o preset "Voice clarity" |

Os dois **medidores** mostram ao vivo o microfone cru do headset e o que os outros ouvem.

No seu app de voz, escolha **Sintonia Mic** ou **Padrão** como entrada.

## Limitações

Ainda não há *noise gate*: o gate que vem no PipeWire 1.6 não mede o sinal e fica sempre fechado. Na prática a redução de ruído já deixa a sala em silêncio entre as palavras.
