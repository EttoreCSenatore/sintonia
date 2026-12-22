#!/usr/bin/env bash
# Render every page of the app to PNG for the docs, from made-up data
# (scripts/screenshot-state.json), in a headless KWin session.
# Needs: kwin_wayland, ImageMagick (magick). Run from the repo root after
# `cargo build`. Output: website/static/img/screenshots/
# (English) and screenshots/pt/ (Portuguese).
set -euo pipefail
out=website/static/img/screenshots
mkdir -p "$out/pt"
state="$PWD/scripts/screenshot-state.json"
shot() { # name page [extra env...]
  local name=$1 page=$2; shift 2
  one "$name" "$page" en "$@"
  one "pt/$name" "$page" pt-BR "$@"
}
one() { # file page language [extra env...]
  local name=$1 page=$2 lang=$3; shift 3
  timeout 30 kwin_wayland --virtual --width 1000 --height 1600 --no-lockscreen \
    --socket "sintonia-shot-${name//\//-}" --exit-with-session \
    "env GDK_BACKEND=wayland SINTONIA_FAKE_STATE=$state SINTONIA_LANG=$lang SINTONIA_PAGE=$page $* SINTONIA_SCREENSHOT=$PWD/$out/$name.png target/debug/sintonia-gui" \
    >/dev/null 2>&1 || true
  test -s "$out/$name.png" || { echo "no screenshot for $name" >&2; exit 1; }
  echo "$out/$name.png"
}
shot mixer mixer
shot headset headset
shot mic mic
shot eq eq SINTONIA_EQ_CHANNEL=game
shot routing routing
shot settings mixer SINTONIA_SETTINGS=general
shot settings-about mixer SINTONIA_SETTINGS=about
