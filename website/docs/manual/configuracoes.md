---
id: configuracoes
title: Configurações
sidebar_position: 6
---

# Configurações

As configurações do app abrem na **engrenagem** do topo da janela, com **Ctrl+,** ou pelo item **Configurações…** do menu da bandeja. A organização segue a do [OMEN Space](https://github.com/omenspace/omen-space): seções em abas, com a aparência e o idioma primeiro e o estado do serviço à vista.

![Configurações → Geral](/img/screenshots/pt/settings.png)

## Geral

| Opção | Padrão | O que faz |
|---|---|---|
| Tema | automático | automático segue o desktop; ou sempre claro, ou sempre escuro |
| Idioma | do sistema | português (Brasil) ou inglês; muda na hora, na janela, na bandeja e nos avisos |
| Iniciar com o sistema | ligado | liga o serviço `sintoniad` e o ícone da bandeja no login |
| Iniciar minimizado | ligado | no login aparece só o ícone da bandeja, sem a janela |
| Manter rodando na bandeja | ligado | fechar a janela deixa o Sintonia na bandeja; para sair, use o menu da bandeja |

**Estado do serviço** mostra se o `sintoniad` está rodando. Se ele parar ou travar, aparece o botão **Iniciar**, e as opções que dependem dele ficam bloqueadas até ele voltar.

Tema e idioma ficam em `~/.config/sintonia/window.json`. Os nomes dos canais e dos presets prontos e a linha de comando continuam em inglês.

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
| Bateria baixa | ligado, avisa em 15 %, de novo em 5 %, e ao ligar o headset já abaixo do nível |
| Avisar em | 15 % (de 5 a 50 %) |
| Carga completa | ligado |

## Sobre

Versão do app (e do serviço, se for diferente: reinicie o serviço depois de atualizar), headset conectado, licença, links para esta documentação, o código e os problemas no GitHub, e os créditos.

![Configurações → Sobre](/img/screenshots/pt/settings-about.png)
