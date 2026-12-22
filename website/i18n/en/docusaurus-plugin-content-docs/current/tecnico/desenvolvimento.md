---
id: desenvolvimento
title: Development
sidebar_position: 3
---

# Development

## Build and test

```bash
cargo build
cargo test
scripts/teste-integracao.sh
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

`teste-integracao.sh` runs the real service on a PipeWire separate from yours, with no sound cards or headset (it needs `bubblewrap`, `wireplumber` and `pactl`/`pacat`). It covers routing, sound server restarts, default devices, the EQ editor and Settings. Your sound and settings are not touched.

The window's texts are in English in the code, inside `tr("…")`; the translation is in `crates/sintonia-gui/src/i18n/pt_br.rs`. A test fails if one is missing. `scripts/screenshots.sh` renders the screenshots in both languages.

To run the development build instead of the installed one:

```bash
systemctl --user stop sintoniad
cargo run -p sintoniad
cargo run -p sintonia-gui
```

## Screenshots

The screenshots in these docs are made without a screen, in a virtual KWin, from **made-up data** (`scripts/screenshot-state.json`). So no real app, device or name of whoever takes them ends up on the site.

```bash
cargo build
./scripts/screenshots.sh
```

Variables the script uses: `SINTONIA_FAKE_STATE` (state read from a file instead of the service), `SINTONIA_PAGE`, `SINTONIA_EQ_CHANNEL`, `SINTONIA_SETTINGS` (opens Settings on a section) and `SINTONIA_SCREENSHOT` (writes the PNG and exits).

## Documentation

The site uses Docusaurus, in Portuguese (default) and English. Every page in `website/docs/` needs its version in `website/i18n/en/docusaurus-plugin-content-docs/current/` with the same structure; CI checks it.

```bash
cd website
npm ci
npm start                       # Portuguese
npm start -- --locale en        # English
python3 ../scripts/checar-traducao.py
```

The `overrides` in `package.json` force versions of `domutils` and its family with no known flaws. Cheerio, which only the Docusaurus blog uses, does not work with them: review those entries before turning the blog on.

## CI

On every PR, GitHub Actions runs:

- **Rust** (in a Fedora container, which has GTK 4.18+ and libadwaita 1.7+): `cargo fmt`, `clippy -D warnings`, tests, a release build, and `cargo-deny` for dependency licences and RustSec security advisories;
- **Docs**: types, npm audit, dependency licences, pt/en parity and the build;
- action pinning by SHA (`scripts/checar-fixacao.py`).

On `main`, the site is deployed to GitHub Pages.
