# Changelog

Formato / Format: [Keep a Changelog](https://keepachangelog.com/), [SemVer](https://semver.org/). Entradas em inglês e português / Entries in English and Portuguese.

## [Unreleased]

### Security / Segurança
- The tray icon uses a fixed D-Bus library: a malformed message could cut it off from the desktop ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)). / O ícone da bandeja usa uma biblioteca D-Bus corrigida: uma mensagem malformada podia desconectá-lo da área de trabalho ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)).

## [0.8.1] - 2026-12-22

### Added / Adicionado
- A low-battery warning when the headset is turned on already low. / Aviso de bateria baixa quando o headset é ligado já com pouca carga.

### Fixed / Corrigido
- Fast turns of the ChatMix wheel go straight to the newest position instead of catching up step by step. / Giros rápidos da roda ChatMix vão direto para a posição mais nova, em vez de passar por cada passo.
- If the service hangs, the window says so instead of freezing its values, and Start in Settings restarts it. / Se o serviço travar, a janela avisa em vez de parar de atualizar, e Iniciar nas Configurações o reinicia.
- "Other output" no longer shows as a choice that does nothing: "Outside Sintonia" appears only for apps playing elsewhere. / "Outra saída" não aparece mais como opção sem efeito: "Fora do Sintonia" aparece só para apps que tocam em outro lugar.

## [0.8.0] - 2026-12-22

### Added / Adicionado
- **The app speaks Portuguese**: window, tray and notifications in English or Brazilian Portuguese; follows the system, or pick one in Settings (changes right away). / **O app fala português**: janela, bandeja e avisos em inglês ou português do Brasil; segue o sistema, ou escolha nas Configurações (muda na hora).
- **Theme**: auto, light or dark. / **Tema**: automático, claro ou escuro.
- **Service status** in Settings, with a Start button when it is stopped. / **Estado do serviço** nas Configurações, com um botão Iniciar quando ele está parado.

### Changed / Alterado
- Settings now follow the layout of [OMEN Space](https://github.com/omenspace/omen-space). The 0.7.0 notes and docs named OMEN Gaming Hub by mistake. / As Configurações agora seguem a organização do [OMEN Space](https://github.com/omenspace/omen-space). As notas da 0.7.0 e a documentação citavam o OMEN Gaming Hub por engano.

### Fixed / Corrigido
- The tray's low-battery icon follows the level you chose, not always 15 %. / O ícone de bateria baixa na bandeja segue o nível que você escolheu, não sempre 15 %.

## [0.7.2] - 2026-12-22

### Fixed / Corrigido
- **Apps sometimes missed their channel**: a rule's move could be undone while the app was still connecting (about 1 start in 3 in testing). Sintonia now checks that it stuck. / **Apps às vezes não iam para o canal certo**: a regra podia ser desfeita enquanto o app ainda conectava (cerca de 1 em cada 3 vezes nos testes). O Sintonia agora confere se a mudança ficou.
- **Routing stopped after a sound server restart**, until Sintonia was restarted. / **O roteamento parava depois que o servidor de som reiniciava**, até reiniciar o Sintonia.
- **An EQ edit could land on another channel** when switching channels right after it. / **Um ajuste de EQ podia ir para outro canal** ao trocar de canal logo depois.
- **Your own default mic or output is kept** when Sintonia stops, if you picked another one. / **Seu microfone ou saída padrão é mantido** quando o Sintonia para, se você escolheu outro.
- **Each control changes only its own value**, so an outdated window no longer overwrites other settings. / **Cada controle muda só o próprio valor**, então uma janela desatualizada não sobrescreve mais outras configurações.
- Headset controls no longer jump back for a moment after a change. / Os controles do headset não voltam mais por um instante depois de uma mudança.
- If switching surround fails, all channels come back instead of Game staying missing. / Se a troca do surround falhar, todos os canais voltam, em vez de o Game sumir.
- `install.sh` keeps your autostart choices on updates, and updates the udev rule when it changes. / `install.sh` mantém suas escolhas de início automático ao atualizar e atualiza a regra udev quando ela muda.
- **The tray icon kept the NVIDIA GPU awake on hybrid laptops**: GTK's default Vulkan renderer and NVIDIA's EGL opened `/dev/nvidia*`, so the dGPU could not runtime-suspend (RTD3) while Sintonia sat in the tray. On machines with an NVIDIA card plus an Intel/AMD one, the app now draws with GL through Mesa on the integrated GPU, and the hidden tray opens no GPU at all. `GSK_RENDERER`, `__EGL_VENDOR_LIBRARY_*`, `DRI_PRIME` or `prime-run` set by you still win. / **O ícone da bandeja mantinha a GPU NVIDIA acordada em notebooks híbridos**: o renderizador Vulkan padrão do GTK e o EGL da NVIDIA abriam `/dev/nvidia*`, então a dGPU não conseguia suspender (RTD3) enquanto o Sintonia ficava na bandeja. Em máquinas com uma placa NVIDIA mais uma Intel/AMD, o app agora desenha com GL pelo Mesa na GPU integrada, e a bandeja escondida não abre GPU nenhuma. `GSK_RENDERER`, `__EGL_VENDOR_LIBRARY_*`, `DRI_PRIME` ou `prime-run` definidos por você continuam valendo.

### Added / Adicionado
- `scripts/teste-integracao.sh`: tests the real service on an isolated PipeWire, also in CI. / `scripts/teste-integracao.sh`: testa o serviço de verdade num PipeWire isolado, também na CI.

## [0.7.1] - 2026-12-13

### Fixed / Corrigido
- **CPU use when nothing needs it**: Sintonia Mic and the stream mix are now connected only while an app records them (watched live with `pw-link -m`), and the mic asks for a 1024-sample quantum. Before, they kept the headset mic, WebRTC and all four channels running at a 256-sample quantum all the time (~30 % of a core); now idle channels and the mic cost nothing (~4 % total with music playing). / **Uso de CPU sem necessidade**: o Sintonia Mic e a mixagem de stream agora só ficam ligados enquanto algum app grava deles (acompanhado ao vivo com `pw-link -m`), e o microfone pede quantum de 1024 amostras. Antes eles mantinham o microfone do headset, o WebRTC e os quatro canais rodando com quantum de 256 o tempo todo (~30 % de um núcleo); agora canais parados e o microfone não gastam nada (~4 % no total tocando música).

## [0.7.0] - 2026-12-13

### Added / Adicionado
- **Settings dialog** in the style of OMEN Gaming Hub (gear button, Ctrl+, or the tray menu): start with the system, start minimized, keep running in the tray, Sintonia Game / Sintonia Mic as defaults, low-battery level and notifications, About with versions, links and credits. / **Janela de Configurações** no estilo do OMEN Gaming Hub (engrenagem, Ctrl+, ou menu da bandeja): iniciar com o sistema, iniciar minimizado, manter na bandeja, Sintonia Game / Sintonia Mic como padrão, nível e avisos de bateria, Sobre com versões, links e créditos.
- `sintonia autostart on|off`. / `sintonia autostart on|off`.
- Documentation site (pt-BR + English), CI, and screenshots made from made-up data (`scripts/screenshots.sh`). / Site de documentação (pt-BR + inglês), CI e capturas feitas com dados inventados (`scripts/screenshots.sh`).

### Fixed / Corrigido
- Turning off "Sintonia Mic as default input" after a restart now falls back to the headset mic. / Desligar "Sintonia Mic como entrada padrão" depois de reiniciar agora volta para o microfone do headset.

## [0.6.0] - 2026-12-13
- Streamer mode: a separate "Sintonia Stream" mix for OBS, with its own volume and mute per channel and for the mic. / Modo streamer: uma mixagem "Sintonia Stream" separada para o OBS, com volume e mudo próprios por canal e para o microfone.

## [0.5.0] - 2026-12-13
- Virtual 7.1 surround on the Game channel (SOFA spatializer, MIT KEMAR HRTF). / Surround 7.1 virtual no canal Game (espacializador SOFA, HRTF MIT KEMAR).

## [0.4.0] - 2026-12-13
- Sintonia Mic: WebRTC noise reduction, keyboard suppression, rumble filter, auto gain, gain and a mic EQ; Mic page with live meters. / Sintonia Mic: redução de ruído WebRTC, supressão do teclado, filtro de graves, ganho automático, ganho e EQ do microfone; página Mic com medidores ao vivo.

## [0.3.0] - 2026-12-13
- Sonar-style 10-band parametric EQ on every channel, presets, AutoEq import/export and a Nova 7 correction curve; EQ changes never interrupt playback (0.3.2). / EQ paramétrico de 10 bandas em cada canal, presets, importar/exportar AutoEq e curva de correção do Nova 7; mudanças de EQ não interrompem o som (0.3.2).

## [0.2.0] - 2026-12-13
- Desktop app (GTK 4 / libadwaita), tray icon and battery notifications. / App de desktop (GTK 4 / libadwaita), ícone na bandeja e avisos de bateria.

## [0.1.0] - 2026-12-13
- Nova 7 protocol, `sintonia` CLI, `sintoniad` service with Sonar-style channels, ChatMix wheel and app routing. / Protocolo do Nova 7, CLI `sintonia`, serviço `sintoniad` com canais no estilo do Sonar, roda ChatMix e roteamento de apps.
