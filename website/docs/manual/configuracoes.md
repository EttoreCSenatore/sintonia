---
id: configuracoes
title: Configurações
sidebar_position: 6
---

# Configurações

As configurações do app abrem na **engrenagem** do topo da janela, com **Ctrl+,** ou pelo item **Configurações…** do menu da bandeja. A organização segue a do OMEN Gaming Hub: uma janela própria com seções em abas.

![Configurações → Geral](/img/screenshots/settings.png)

## Geral

| Opção | Padrão | O que faz |
|---|---|---|
| Iniciar com o sistema | ligado | liga o serviço `sintoniad` e o ícone da bandeja no login |
| Iniciar minimizado | ligado | no login aparece só o ícone da bandeja, sem a janela |
| Manter rodando na bandeja | ligado | fechar a janela deixa o Sintonia na bandeja; para sair, use o menu da bandeja |

"Iniciar com o sistema" é o mesmo que `sintonia autostart on|off`: liga o serviço de usuário do systemd e grava `~/.config/autostart/sintonia-gui.desktop`.

## Áudio

| Opção | Padrão | O que faz |
|---|---|---|
| Sintonia Game como saída padrão | ligado | apps que usam a saída padrão tocam no Game |
| Sintonia Mic como entrada padrão | ligado | apps que usam a entrada padrão recebem o microfone tratado |

Ao desligar, a saída padrão volta para o headset e a entrada para a anterior (ou o microfone do headset).

## Notificações

| Opção | Padrão |
|---|---|
| Bateria baixa | ligado, avisa em 15 % e de novo em 5 % |
| Avisar em | 15 % (de 5 a 50 %) |
| Carga completa | ligado |

## Sobre

Versão do app (e do serviço, se for diferente: reinicie o serviço depois de atualizar), headset conectado, licença, links para esta documentação, o código e os problemas no GitHub, e os créditos.

![Configurações → Sobre](/img/screenshots/settings-about.png)
