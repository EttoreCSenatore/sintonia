# Sintonia

[English](README.en.md) · [Documentação](https://ettorecsenatore.github.io/sintonia/)

App para Linux que controla o headset sem fio **SteelSeries Arctis Nova 7**, que não tem software oficial no Linux. Faz o que o SteelSeries GG e o Sonar fazem no Windows, e um pouco mais. Escrito em Rust, com áudio pelo PipeWire. Software livre (AGPL-3.0-or-later), sem ligação com a SteelSeries.

**Estado:** v0.8.0, testado no Nova 7 (`1038:22a1`, firmware 2.31) com PipeWire 1.6 no KDE Plasma.

![A página Mixer](website/static/img/screenshots/pt/mixer.png)

## O que ele faz

- **Mixer** com os canais Game, Chat, Media e Aux, volume e mudo por canal, regras que mandam cada app para o seu canal, e a **roda ChatMix** do headset funcionando
- **Equalizador paramétrico** de 10 bandas em cada canal, com curva ao vivo, presets, importação do AutoEq e uma curva de correção para o Nova 7; trocar de preset não interrompe o som
- **Sintonia Mic**: redução de ruído, supressão do teclado, filtro de graves, ganho e EQ do microfone, com medidores ao vivo
- **Surround 7.1 virtual** no Game (HRTF MIT KEMAR)
- **Modo streamer**: uma mixagem separada, Sintonia Stream, para o OBS
- **Headset**: bateria, sidetone, volume e LED do microfone, limitador, desligamento automático, Bluetooth, EQ do próprio headset
- **Configurações** no modelo do [OMEN Space](https://github.com/omenspace/omen-space): tema, idioma (português e inglês), estado do serviço, iniciar com o sistema, bandeja, dispositivos padrão, avisos de bateria
- Ícone na bandeja e uma **CLI** (`sintonia`) com tudo

## Instalar

Precisa de Rust, GTK 4.18+, libadwaita 1.7+, PipeWire com `pipewire-pulse`, `notify-send` e (para o surround) `libmysofa`.

```bash
git clone https://github.com/EttoreCSenatore/sintonia
cd sintonia
./dist/install.sh
```

Detalhes em [Instalação](https://ettorecsenatore.github.io/sintonia/docs/instalacao). No seu app de voz, escolha **Sintonia Chat** como saída e **Sintonia Mic** como entrada.

## Documentação

[ettorecsenatore.github.io/sintonia](https://ettorecsenatore.github.io/sintonia/), em português e inglês: manual de cada página, CLI, arquitetura, protocolo USB e roadmap.

## Contribuir e segurança

Veja [CONTRIBUTING.md](CONTRIBUTING.md) e o [Código de Conduta](CODE_OF_CONDUCT.md). Falhas de segurança: relato privado, veja [SECURITY.md](SECURITY.md).

## Licença

Código: [AGPL-3.0-or-later](LICENSE). Documentação: [CC BY-SA 4.0](LICENSE-DOCS.md). Créditos e marcas: [NOTICE](NOTICE). O preset de correção do Nova 7 vem do [AutoEq](https://github.com/jaakkopasanen/AutoEq) (MIT).
