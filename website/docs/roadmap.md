---
id: roadmap
title: Roadmap
sidebar_position: 9
---

# Roteiro

Objetivo: tudo o que o SteelSeries GG + Sonar fazem pelo Arctis Nova 7 no
Windows, mais boas ideias de outros apps de headset (EasyEffects, G Hub,
Synapse, HeadsetControl, OMEN Gaming Hub) que funcionam com este headset no Linux.

Status: ✅ feito · 🔬 feito, falta conferir no headset · ⏳ próximo · 📋 planejado

## S0 — Base (v0.1)
- ✅ Encontra o headset via hidraw (12 IDs de Nova 7), sem root (udev `uaccess`)
- ✅ Bateria %, carregando, headset ligado/desligado
- 🔬 Sidetone, volume do mic, brilho do LED do mic, limitador de volume, desligamento automático
- 🔬 Bluetooth ao ligar, comportamento em chamadas Bluetooth
- 🔬 EQ de 10 bandas no headset + presets (Flat, Bass, Focus, Smiley)
- ✅ Configurações salvas e reaplicadas sempre que o headset liga
- ✅ CLI `sintonia` (texto e `--json`)

## S1 — Mixer estilo Sonar (v0.1)
- ✅ Canais virtuais: Game, Chat, Media, Aux (PipeWire); Game vira a saída padrão
- ✅ Roda ChatMix equilibra Game ↔ Chat, na hora (eventos enviados pelo headset)
- ✅ Regras de roteamento por app (Discord → Chat, Spotify → Media, …) e mover streams ao vivo
- ✅ Volume/mudo por canal, sincronizado com o mixer do desktop
- ✅ Se recupera sozinho quando o dongle/PipeWire volta
- ✅ Serviço systemd de usuário, script de instalação

## S2 — App de desktop (v0.2)
- ✅ Janela GTK4 / libadwaita: páginas Mixer, Headset, Mic, Equalizador, Roteamento
- ✅ Ícone na bandeja (StatusNotifierItem, funciona no KDE): bateria, ícone de bateria baixa, abrir/sair
- ✅ Notificações: bateria baixa (15 %, 5 %), carga completa
- ✅ Tema claro/escuro, app em português e inglês, estado do serviço nas Configurações, no modelo do [OMEN Space](https://github.com/omenspace/omen-space) (v0.8)
- ✅ Configurações: iniciar com o sistema, iniciar minimizado, bandeja, dispositivos padrão, avisos de bateria, Sobre (v0.7)
- 📋 Mudo rápido e leitura da roda no menu da bandeja; avisos de headset ligado/desligado

## S3 — EQ do Sonar (v0.3)
- ✅ EQ paramétrico por canal (10 bandas: pico, shelves, passa-altas/baixas, notch, Q) via filter-chain do PipeWire, ao vivo
- ✅ Curva de resposta, pré-amplificação, liga/desliga por canal
- ✅ Presets prontos (Passos, Imersão, Clareza de voz, Graves, Música), presets salvos do usuário, importar/exportar AutoEq / Equalizer APO
- ✅ Curva de correção AutoEq para o Nova 7 (não existe no Sonar)
- 📋 Arrastar os pontos na curva; presets por jogo trocam junto com os perfis do S6

## S4 — Microfone (v0.4)
- ✅ Fonte virtual "Sintonia Mic", definida como entrada padrão (a anterior volta quando para)
- ✅ Redução de ruído do WebRTC ≈ ClearCast do Sonar, supressão de cliques de teclado, filtro de ronco, ganho automático (AGC)
- ✅ Ganho de saída e EQ paramétrico de 10 bandas no mic (o mesmo editor e presets dos canais)
- ✅ Página Mic com medidores ao vivo: mic cru do headset vs. o que os outros ouvem
- 📋 Noise gate: o `noisegate` embutido do PipeWire 1.6 nunca mede o sinal (Level preso em 0); precisa de outro gate (plugin LV2 ou um PipeWire corrigido)
- 📋 Compressor; remoção de ruído por IA mais forte (RNNoise / DeepFilterNet) quando instalada
- 📋 Teste de mic (gravar + ouvir); redução de ruído no áudio recebido do Chat (Sonar)

## S5 — Espacial e streaming ✅
- ✅ Surround 7.1 virtual no Game (spatializer SOFA, HRTF MIT KEMAR da libmysofa) ≈ Spatial Audio do Sonar (v0.5)
- 📋 Escolher outra HRTF (arquivo SOFA) e os ângulos dos alto-falantes; surround em outros canais
- ✅ Modo streamer: um mix separado "Sintonia Stream" para o OBS, com volume e mudo próprios por canal e para o mic (v0.6)

## S6 — Além do Sonar 📋
- Perfis que trocam sozinhos conforme o jogo/app aberto (G Hub, Synapse)
- Auto-ducking: abaixa o Game quando alguém fala no Chat (como a atenuação do Discord)
- Remapear a roda (ex.: Game ↔ Media, ou retorno do mic)
- Atalhos globais, modo noturno (compressor de loudness), crossfeed, reforço de graves
- Medidores de nível, histórico de bateria, API D-Bus, widget do KDE Plasma

## S7 — Lançamento 📋
- ✅ CI, site de documentação (pt/en) e capturas de tela com dados inventados (v0.7)
- 📋 Pacote AUR, binários de release
