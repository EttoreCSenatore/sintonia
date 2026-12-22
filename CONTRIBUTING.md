# Contribuindo / Contributing

[Português](#português) · [English](#english)

## Português

Obrigado pelo interesse! O Sintonia é mantido por uma pessoa, então contribuições pequenas e focadas são as mais fáceis de revisar.

### Antes de começar

- **Vulnerabilidade?** Não abra issue: use o [relato privado](https://github.com/EttoreCSenatore/sintonia/security/advisories/new) (veja [SECURITY.md](SECURITY.md)).
- **Bug ou ideia?** Abra uma issue com o modelo correspondente. Para mudanças grandes, combine na issue antes de escrever o código.
- **Nunca** coloque dados pessoais (nomes de dispositivos, endereços Bluetooth, a sua lista de apps) em issues, PRs ou capturas de tela. As capturas da documentação vêm de `scripts/screenshots.sh`, com dados inventados.
- Outro headset da SteelSeries? Capturas do protocolo (com `usbhid-dump` ou Wireshark) numa issue ajudam muito.

### Ambiente

Requisitos e comandos estão em [Desenvolvimento](https://ettorecsenatore.github.io/sintonia/docs/tecnico/desenvolvimento). O mínimo antes de abrir um PR:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/teste-integracao.sh
python3 -I scripts/checar-fixacao.py
```

### O pull request

- Uma mudança por PR, a partir de um branch, com uma descrição do quê e do porquê. O PR é integrado com squash depois da CI verde e da revisão.
- **Documentação nas duas línguas**: toda página em `website/docs/` tem a versão em inglês em `website/i18n/en/...` com a mesma estrutura (a CI confere).
- Entrada em `CHANGELOG.md`, em "Unreleased", para mudanças visíveis.
- Dependências novas só com licença compatível com a AGPL (a CI confere com o `cargo-deny`) e com motivo no PR.

### Licença

Ao contribuir, você concorda que o código é licenciado sob a [AGPL-3.0-or-later](LICENSE) e a documentação sob a [CC BY-SA 4.0](LICENSE-DOCS.md), as mesmas licenças do projeto. Não há CLA. Siga o [Código de Conduta](CODE_OF_CONDUCT.md).

## English

Thanks for your interest! Sintonia is maintained by one person, so small, focused contributions are the easiest to review.

### Before you start

- **A vulnerability?** Don't open an issue: use [private reporting](https://github.com/EttoreCSenatore/sintonia/security/advisories/new) (see [SECURITY.md](SECURITY.md)).
- **A bug or an idea?** Open an issue with the matching template. For big changes, agree on the issue before writing code.
- **Never** put personal data (device names, Bluetooth addresses, your app list) in issues, PRs or screenshots. The docs screenshots come from `scripts/screenshots.sh`, with made-up data.
- Another SteelSeries headset? Protocol captures (with `usbhid-dump` or Wireshark) in an issue help a lot.

### Setup

Requirements and commands are in [Development](https://ettorecsenatore.github.io/sintonia/en/docs/tecnico/desenvolvimento). The minimum before opening a PR:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
scripts/teste-integracao.sh
python3 -I scripts/checar-fixacao.py
```

### The pull request

- One change per PR, from a branch, describing what and why. PRs are squash-merged after green CI and review.
- **Docs in both languages**: every page in `website/docs/` has its English version in `website/i18n/en/...` with the same structure (CI checks it).
- A `CHANGELOG.md` entry under "Unreleased" for visible changes.
- New dependencies only with an AGPL-compatible licence (CI checks with `cargo-deny`) and a reason in the PR.

### Licence

By contributing you agree that code is licensed under [AGPL-3.0-or-later](LICENSE) and docs under [CC BY-SA 4.0](LICENSE-DOCS.md), the project's own licences. There is no CLA. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
