---
id: cli
title: Linha de comando
sidebar_position: 7
---

# Linha de comando

Tudo que o app faz também está no comando `sintonia`. Sem argumentos ele mostra o estado; `--json` dá a saída em JSON.

```bash
sintonia                      # bateria, roda, canais, apps tocando
sintonia sidetone medium
sintonia eq bass              # EQ do headset; ou 10 ganhos em dB: sintonia eq 3 2 0 0 0 0 0 1 2 3
sintonia volume chat 80
sintonia route firefox media  # manda o Firefox para o Media daqui para frente
sintonia move 396 chat        # move um app tocando agora
sintonia ceq game preset "Footsteps (FPS)"   # EQ do canal; também: show, presets, band, import, export
sintonia mic                  # Sintonia Mic; também: on/off, noise, keyboard, agc, high-pass, gain
sintonia ceq mic preset "Voice clarity"      # o microfone tem EQ próprio
sintonia surround on          # 7.1 virtual no Game
sintonia stream on            # modo streamer; também: volume <canal|mic> <0-150>, mute …
sintonia autostart on         # iniciar com o sistema
sintonia --help
```

As configurações ficam em `~/.config/sintonia/config.toml`.
