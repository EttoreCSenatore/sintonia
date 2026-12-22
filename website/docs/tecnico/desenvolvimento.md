---
id: desenvolvimento
title: Desenvolvimento
sidebar_position: 3
---

# Desenvolvimento

## Compilar e testar

```bash
cargo build
cargo test
scripts/teste-integracao.sh
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

`teste-integracao.sh` roda o serviço de verdade num PipeWire separado do seu, sem placas de som nem o headset (precisa de `bubblewrap`, `wireplumber` e `pactl`/`pacat`). Ele cobre roteamento, reinício do servidor de som, dispositivos padrão, o editor de EQ e as Configurações. Seu som e suas configurações não são tocados.

Os textos da janela ficam em inglês no código, dentro de `tr("…")`; a tradução fica em `crates/sintonia-gui/src/i18n/pt_br.rs`. Um teste falha se faltar alguma. `scripts/screenshots.sh` gera as capturas nos dois idiomas.

Para rodar a versão de desenvolvimento no lugar da instalada:

```bash
systemctl --user stop sintoniad
cargo run -p sintoniad
cargo run -p sintonia-gui
```

## Capturas de tela

As capturas desta documentação são geradas sem tela, num KWin virtual, a partir de **dados inventados** (`scripts/screenshot-state.json`). Assim nenhum app, dispositivo ou nome real de quem tira as capturas vai parar no site.

```bash
cargo build
./scripts/screenshots.sh
```

Variáveis usadas pelo script: `SINTONIA_FAKE_STATE` (estado lido de um arquivo em vez do serviço), `SINTONIA_PAGE`, `SINTONIA_EQ_CHANNEL`, `SINTONIA_SETTINGS` (abre Configurações numa seção) e `SINTONIA_SCREENSHOT` (grava o PNG e sai).

## Documentação

O site usa Docusaurus, em português (padrão) e inglês. Toda página em `website/docs/` precisa da versão em `website/i18n/en/docusaurus-plugin-content-docs/current/` com a mesma estrutura; o CI confere.

```bash
cd website
npm ci
npm start                       # português
npm start -- --locale en        # inglês
python3 ../scripts/checar-traducao.py
```

O `overrides` do `package.json` força versões sem falhas conhecidas de `domutils` e família. O cheerio, que só o blog do Docusaurus usa, não funciona com elas: antes de ligar o blog, reveja esses itens.

## CI

A cada PR o GitHub Actions roda:

- **Rust** (num contêiner Fedora, que tem GTK 4.18+ e libadwaita 1.7+): `cargo fmt`, `clippy -D warnings`, testes, build de release, e o `cargo-deny` para licenças das dependências e avisos de segurança do RustSec;
- **Docs**: tipos, auditoria do npm, licenças das dependências, paridade pt/en e build;
- fixação das ações por SHA (`scripts/checar-fixacao.py`).

Na `main`, o site vai para o GitHub Pages.
