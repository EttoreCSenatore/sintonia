# Sintonia

[English](README.md)

App de controle para Linux do headset sem fio **SteelSeries Arctis Nova 7**,
que não tem software oficial para Linux. O Sintonia quer fazer o que o
SteelSeries GG e o Sonar fazem no Windows, e mais. Escrito em Rust, licença AGPL-3.0.

## O que já funciona (v0.6)
- Nível de bateria, se está carregando, headset ligado/desligado
- Configurações do headset: sidetone, volume do mic, LED do mic, limitador de
  volume, desligamento automático, opções de Bluetooth, EQ de 10 bandas no
  headset com presets. Elas ficam salvas e são reaplicadas sempre que o headset liga.
- Saídas virtuais estilo Sonar **Game, Chat, Media, Aux**, com volume e mudo por
  canal e roteamento automático por app (Discord → Chat, Spotify → Media, …)
- A **roda ChatMix** equilibra Game e Chat, como no Windows
- **App de desktop** (GTK4 / libadwaita) com as páginas Mixer, Headset, Mic,
  Equalizador e Roteamento, mais um **ícone na bandeja** com bateria e roda
- Notificações de bateria baixa (15 % e 5 %) e de carga completa
- **EQ paramétrico em cada canal**, como no Sonar: 10 bandas (pico, shelves,
  passa-altas/baixas, notch), pré-amplificação, curva de resposta ao vivo, presets
  prontos (Passos/FPS, Clareza de voz, Graves…), seus próprios presets e
  importação/exportação no formato AutoEq / Equalizer APO. Inclui uma **curva de
  correção para o Nova 7** do AutoEq.
- **Sintonia Mic**, como o ClearCast do Sonar: o mic do headset com redução de
  ruído, supressão de cliques de teclado, filtro de ronco, ganho automático
  opcional, ganho de saída e um EQ paramétrico próprio. Ele vira a entrada
  padrão; medidores de nível ao vivo mostram o mic cru ao lado do que os outros
  ouvem.
- **Surround 7.1 virtual** no canal Game, como o Spatial Audio do Sonar: jogos
  com saída 7.1 são posicionados ao redor da sua cabeça com uma HRTF (MIT KEMAR,
  que vem com a libmysofa), então dá para distinguir frente e trás. O EQ do Game
  continua valendo.
- **Modo streamer**, como no Sonar: um segundo mix, **Sintonia Stream**, para o
  OBS, com volume e mudo próprios para cada canal e para o mic. Os seus volumes,
  a roda, o EQ do seu fone e o surround não chegam à transmissão.

| Mixer | Headset |
|---|---|
| ![Mixer](docs/screenshots/mixer.png) | ![Headset](docs/screenshots/headset.png) |
| **Mic** | **Equalizador** |
| ![Mic](docs/screenshots/mic.png) | ![Equalizador](docs/screenshots/eq.png) |
| **Roteamento** | |
| ![Roteamento](docs/screenshots/routing.png) | |

Veja [docs/ROADMAP.pt-BR.md](docs/ROADMAP.pt-BR.md) para os próximos passos:
perfis automáticos e mais.

## Instalação
Precisa de Rust, GTK 4 e libadwaita, PipeWire com `pipewire-pulse` (para o `pactl`),
`pw-loopback` e `notify-send` (libnotify) para as notificações.

```bash
./dist/install.sh
```

O script compila o Sintonia, instala em `~/.local/bin`, adiciona uma regra udev
(pede sudo uma vez) que dá acesso ao headset para o usuário logado, e inicia o
serviço de usuário `sintoniad`. Também coloca o Sintonia no menu de apps e
inicia o ícone da bandeja no login (apague `~/.config/autostart/sintonia-gui.desktop`
se não quiser).

## Uso
Abra o **Sintonia** pelo menu de apps ou clique no ícone da bandeja. Fechar a
janela mantém o ícone na bandeja; para sair, use o menu dele. Cada canal tem o
seu próprio EQ: a página Equalizador abre no canal que está tocando, marca com ♪
os canais com áudio e mostra quais apps estão em cada canal. Os mesmos controles
estão na CLI:

```bash
sintonia                      # status: bateria, roda, canais, streams
sintonia sidetone medium
sintonia eq bass              # ou 10 ganhos em dB: sintonia eq 3 2 0 0 0 0 0 1 2 3
sintonia volume chat 80
sintonia route firefox media  # manda o Firefox para o canal Media daqui em diante
sintonia ceq game preset "Footsteps (FPS)"   # EQ do canal; também: show, presets, band, import, export
sintonia move 396 chat        # move um stream que está tocando agora
sintonia mic                  # Sintonia Mic: mostra; também on/off, noise, keyboard, agc, high-pass, gain
sintonia ceq mic preset "Voice clarity"      # o mic tem o seu próprio EQ
sintonia surround on          # 7.1 virtual no Game
sintonia stream on            # modo streamer; também: volume <canal|mic> <0-150>, mute …
sintonia autostart on         # inicia o serviço e o ícone da bandeja no login (também na página Headset)
sintonia --help
```

No seu app de voz (Discord, TeamSpeak…), escolha **Sintonia Chat** como saída e
**Sintonia Mic** (ou Padrão) como entrada.
As configurações ficam em `~/.config/sintonia/config.toml`.

## Como funciona
O `sintoniad` conversa com o headset via hidraw ([protocolo](docs/PROTOCOL.pt-BR.md))
e cria um filter-chain do PipeWire por canal: os apps tocam no sink virtual, a
cadeia aplica o EQ do canal e toca no headset. Cada banda tem os seis tipos de
filtro, com os que não estão em uso ajustados para não alterar o som, então toda
mudança no EQ (inclusive trocar de preset) vale na hora, sem interromper o que
está tocando. A roda ajusta o volume da saída de cada cadeia, então
os volumes de canal que você define no mixer do desktop não são alterados.
Quando o daemon para, os canais somem e a sua saída padrão anterior volta.

Com o surround ligado, o sink do Game tem 8 canais (7.1). Cada um passa pelo
spatializer SOFA do PipeWire no ângulo do seu alto-falante (frente ±30°, laterais
±90°, trás ±150°), os resultados são mixados por ouvido e o EQ do Game roda em
cada ouvido. Ligar ou desligar recria só o canal Game (menos de um segundo),
mantendo o volume e os apps dele. Custa cerca de 10 % de um núcleo da CPU
enquanto o Game está tocando.

O modo streamer é mais um filter-chain. O Sintonia liga o monitor do sink de
cada canal a ele; os monitores levam o áudio dos apps antes do volume do canal,
da roda, do EQ e do surround, e é isso que torna o mix da transmissão
independente. O Game em 7.1 é reduzido a estéreo (laterais e traseiras para o
seu lado, centro para os dois). Cada entrada tem um ganho ao vivo, e o resultado
é a fonte "Sintonia Stream".

O Sintonia Mic são dois processos do PipeWire. O primeiro roda a redução de
ruído do WebRTC no mic do headset (o módulo echo-cancel, sem usar o caminho de
eco do alto-falante); o segundo aplica o ganho e o EQ do mic e cria a fonte
"Sintonia Mic". Mudar uma opção do WebRTC reinicia só o primeiro, então os apps
não perdem o mic. Ainda não há noise gate: o gate embutido do PipeWire 1.6
nunca mede o sinal (a entrada Level fica presa em 0), e a redução de ruído já
silencia o ambiente entre as palavras.

## Créditos
O preset de correção do Nova 7 vem do [AutoEq](https://github.com/jaakkopasanen/AutoEq)
(licença MIT, © Jaakko Pasanen), a partir de uma medição da Rtings.

## Headsets suportados
Arctis Nova 7, 7X, 7x v2, Nova 7 Wireless Gen 2, edições Diablo IV e WoW
(IDs USB em `dist/70-sintonia.rules`). Testado no Nova 7 `1038:22a1`.

## Licença
AGPL-3.0-or-later. Sem vínculo com a SteelSeries.
