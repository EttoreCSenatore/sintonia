---
id: mixer
title: Mixer
sidebar_position: 1
---

# Mixer

![A página Mixer](/img/screenshots/pt/mixer.png)

## Canais

O Sintonia cria quatro saídas virtuais, como o Sonar: **Game**, **Chat**, **Media** e **Aux**. Cada app toca em uma delas, e cada uma tem volume, mudo e [equalizador](equalizador.md) próprios. **Sintonia Game** vira a saída padrão enquanto o Sintonia roda (dá para desligar em [Configurações](configuracoes.md)).

## ChatMix

A roda do headset equilibra Game e Chat: girando para Chat, o Game abaixa, e o contrário. O Sintonia recebe os eventos da roda na hora e mostra a posição no topo da página. Os volumes que você define no mixer do sistema não são alterados.

## Tocando agora

Lista os apps que estão tocando e em qual canal. Escolha outro canal para mover o app na hora; **Sempre** cria uma [regra](roteamento.md) para ele. **Fora do Sintonia** indica um app que toca em outra saída.

## Áudio espacial

**Surround 7.1 virtual no Game**: jogos que geram 7.1 são posicionados em volta da sua cabeça com uma HRTF (MIT KEMAR, que vem com o libmysofa), então dá para saber se um som veio da frente ou de trás. Jogos estéreo ficam mais abertos. O EQ do Game continua valendo. Ligar ou desligar reinicia só o canal Game por menos de um segundo. No jogo, escolha saída **7.1** (ou "fones" com surround desligado no jogo, se ele tiver o próprio HRTF).

## Modo streamer

Uma segunda mixagem, **Sintonia Stream**, para o OBS. No OBS, adicione uma **Captura de entrada de áudio** com "Sintonia Stream". Cada canal e o microfone têm volume e mudo próprios na live, separados dos seus. O seu EQ de fone, o surround e a roda ChatMix não chegam à live. O microfone começa **mudo** na live, para não vazar sem querer.
