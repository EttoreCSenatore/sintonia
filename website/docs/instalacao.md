---
id: instalacao
title: Instalação
sidebar_position: 2
---

# Instalação

## Requisitos

- Linux com **PipeWire** e `pipewire-pulse` (o `pactl` vem dele)
- **GTK 4.18** e **libadwaita 1.7** ou mais novos
- **Rust** (edição 2024) para compilar
- `notify-send` (libnotify) para os avisos de bateria
- Para o surround: o arquivo HRTF do `libmysofa` (pacote `libmysofa` ou `libmysofa-data`)

No Arch / CachyOS:

```bash
sudo pacman -S --needed rust gtk4 libadwaita pipewire-pulse libnotify libmysofa
```

## Instalar

```bash
git clone https://github.com/EttoreCSenatore/sintonia
cd sintonia
./dist/install.sh
```

O script:

1. compila o Sintonia e instala `sintoniad`, `sintonia` e `sintonia-gui` em `~/.local/bin`;
2. adiciona uma regra do udev (pede `sudo` uma vez) que dá ao usuário logado acesso ao headset, sem precisar de root depois;
3. instala e liga o serviço de usuário `sintoniad`;
4. põe o Sintonia no menu de apps e o ícone da bandeja no início da sessão.

Para não iniciar com o sistema, desligue **Configurações → Geral → Iniciar com o sistema** ou rode `sintonia autostart off`.

## Primeiro uso

Abra **Sintonia** pelo menu de apps ou clique no ícone da bandeja. No seu app de voz (Discord, TeamSpeak…), escolha **Sintonia Chat** como saída e **Sintonia Mic** (ou Padrão) como entrada.

## Atualizar

```bash
git pull
./dist/install.sh
```

O script reinicia o serviço (o som para por um instante) e mantém suas escolhas de **Iniciar com o sistema** e **Iniciar minimizado**. Depois, saia do Sintonia pela bandeja e abra de novo para usar a janela nova.

## Desinstalar

```bash
sintonia autostart off
systemctl --user disable --now sintoniad
rm ~/.local/bin/sintonia ~/.local/bin/sintoniad ~/.local/bin/sintonia-gui
rm ~/.local/share/applications/io.github.EttoreCSenatore.Sintonia.desktop
sudo rm /etc/udev/rules.d/70-sintonia.rules
```

As configurações ficam em `~/.config/sintonia/config.toml`; apague a pasta se quiser removê-las também.
