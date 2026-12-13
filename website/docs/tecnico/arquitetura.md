---
id: arquitetura
title: Arquitetura
sidebar_position: 1
---

# Arquitetura

```mermaid
flowchart LR
  gui[sintonia-gui<br/>janela + bandeja] -- socket Unix JSON --> d
  cli[sintonia<br/>CLI] -- socket Unix JSON --> d
  d[sintoniad<br/>serviço de usuário] -- hidraw --> hs[(Arctis Nova 7)]
  d -- pw-cli / pactl / pw-link --> pw[PipeWire]
  apps[Apps] --> pw
  pw --> hs
```

## Componentes

| Crate | Papel |
|---|---|
| `sintonia-device` | encontra o headset no `hidraw` e fala o [protocolo](protocolo.md) |
| `sintonia-ipc` | tipos compartilhados (pedidos, estado, EQ, mic, stream, configurações) e o cliente do socket |
| `sintonia-audio` | monta os grafos do PipeWire: canais, EQ, surround, microfone, mixagem de stream |
| `sintoniad` | o serviço: lê o headset, aplica configurações, cuida dos canais e responde no socket `$XDG_RUNTIME_DIR/sintonia.sock` |
| `sintonia-cli` | o comando `sintonia` |
| `sintonia-gui` | GTK 4 + libadwaita, ícone da bandeja (StatusNotifierItem) |

O serviço é o único que fala com o headset e com o PipeWire; o app e a CLI só mandam pedidos. As configurações ficam em `~/.config/sintonia/config.toml`.

## Canais e equalizador

Cada canal é um processo `pipewire -c <conf>` com um *filter-chain*: o app toca no *sink* virtual, a cadeia aplica o EQ do canal e toca no headset. Cada banda já tem os seis tipos de filtro (pico, prateleiras, passa-altas, passa-baixas, notch), com os que não estão em uso neutros. Assim, qualquer mudança de EQ, inclusive trocar de preset, é só um `pw-cli set-param` ao vivo, sem reconstruir o canal e sem parar o som. A roda ChatMix ajusta o volume da saída de cada cadeia, sem mexer no volume que você define no mixer do sistema. Quando o serviço para, os canais somem e a saída padrão anterior volta.

## Surround

Com o surround ligado, o *sink* Game tem 8 canais (7.1). Cada um passa pelo espacializador SOFA do PipeWire no seu ângulo (frente ±30°, laterais ±90°, traseiras ±150°, centro 0°), os resultados são somados por ouvido e o EQ do Game roda em cada ouvido. O LFE vai para os dois ouvidos. Ligar ou desligar reconstrói só o canal Game, mantendo volume e apps. Custa cerca de 10 % de um núcleo enquanto o Game toca.

## Modo streamer

Mais um *filter-chain* com 9 entradas sem conexão automática. O Sintonia liga nele o *monitor* de cada canal; o monitor tem o áudio dos apps **antes** do volume do canal, da roda, do EQ e do surround, e é isso que deixa a mixagem da live independente. O Game em 7.1 é dobrado para estéreo. Cada entrada tem um ganho ao vivo, e o resultado é a fonte "Sintonia Stream".

## Microfone

O Sintonia Mic são dois processos do PipeWire. O primeiro roda a redução de ruído WebRTC no microfone do headset (módulo *echo-cancel*, sem usar o caminho do eco). O segundo aplica o ganho e o EQ e fornece a fonte "Sintonia Mic". Mudar uma opção do WebRTC reinicia só o primeiro, então os apps não perdem o microfone.

## Só gasta CPU quando alguém ouve

O PipeWire processa, a cada ciclo, todo nó ligado a algo que está tocando ou gravando. Por isso o Sintonia só liga o microfone tratado e a mixagem de stream quando alguém usa:

- a ligação entre as duas etapas do **Sintonia Mic** só existe enquanto algum app grava "Sintonia Mic" (ou o OBS grava a live com o microfone ligado nela); sem isso, o microfone do headset e o WebRTC ficam parados;
- os monitores dos canais só são ligados à **mixagem de stream** enquanto algo grava "Sintonia Stream";
- o serviço acompanha as ligações ao vivo com `pw-link -m`, então o microfone liga em cerca de 0,1 s quando um app começa a gravar;
- as saídas dos canais são passivas (um canal sem app tocando não roda), e o microfone pede quantum de 1024 amostras em vez dos 480 do WebRTC, que levavam o grafo todo a 256.

Com música tocando e nada gravando, todos os processos do PipeWire juntos usam cerca de 4 % de um núcleo.

## Recuperação

A cada ~2 s o serviço confere se os canais, o microfone e a mixagem de stream estão de pé e os recria se o PipeWire ou o dongle voltarem.
