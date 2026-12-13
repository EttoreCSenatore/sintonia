# Segurança / Security

**Não abra uma issue pública para falhas de segurança.** Use o relato privado do GitHub: [Report a vulnerability](https://github.com/EttoreCSenatore/sintonia/security/advisories/new). Respondo em até 7 dias.

**Do not open a public issue for security problems.** Use GitHub's private reporting: [Report a vulnerability](https://github.com/EttoreCSenatore/sintonia/security/advisories/new). I reply within 7 days.

## Escopo / Scope

- O serviço `sintoniad` roda como o seu usuário, sem root, e só escuta num socket Unix em `$XDG_RUNTIME_DIR` (permissão do próprio usuário). Ele não abre portas de rede.
- A regra do udev dá ao usuário logado acesso ao `hidraw` do headset (só os IDs USB do Nova 7).
- `sintoniad` runs as your user, without root, and only listens on a Unix socket in `$XDG_RUNTIME_DIR` (user-only). It opens no network ports.
- The udev rule gives the logged-in user access to the headset's `hidraw` device (Nova 7 USB IDs only).

Versões suportadas / Supported versions: a última / the latest release.
