---
id: spacestation-pheta-27
kind: game
title: Spacestation Pheta 2.7
summary: >-
  Classic Macintosh multi-screen climbing and puzzle-action platformer by Tad
  Woods (T&T Software) featuring girders, ladders, keys, hazards, and a built-in
  screen editor.
developer: Tad Woods
publisher: T&T Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 5a703cd0d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Spacestation Pheta 2.7 BinHex
      archive (space-station-pheta-27.hqx) on Classic 68K. Dismisses the shareware
      dialog, opens the Pheta menu and starts a New Game, renders Screen 1 with girders,
      ladders, key, exit door, score, lives, and oxygen bar, and processes keyboard
      movement and ladder climbing across 335 frontend ticks (903 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7637
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: d053d1d7f94fdfb8ea482a924ca330171b350a17e3372dd700f10a28da79d056
    size_bytes: 233288
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-station-pheta-27.hqx
    - https://github.com/benletchford/systemless/issues/7637
    license: Shareware
    rights_holder: T&T Software (Tad Woods)
    permission: >-
      Shareware submitted directly by the author Tad Woods (tandtsw@roanoke.infi.net)
      to the public Info-Mac archive (/info-mac/game/arc/space-station-pheta-27.hqx)
      as $9.95 shareware; the in-app shareware dialog explicitly permits redistributing
      unregistered copies.
    notes: >-
      Original BinHex-encoded archive containing Spacestation Pheta 2.7 (Classic
      68K), Pheta Main Screens, and documentation (233,288 bytes, SHA-256
      d053d1d7f94fdfb8ea482a924ca330171b350a17e3372dd700f10a28da79d056).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 379cf10b34040d5e52b8ec95abfb4075343425a76f9ab8bde5c75f5c88b65430
    size_bytes: 2769
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7637
    rights_holder: T&T Software (Tad Woods)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Spacestation
      Pheta 2.7 Macintosh distribution.
    notes: >-
      448-by-320 content-only Classic 68K gameplay capture showing Spacestation Pheta
      2.7 Screen 1 with the player climbing a ladder, red girders, key, exit door,
      score, lives, and oxygen bar, excluding the Classic Mac menu bar and host UI.
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-station-pheta-27.hqx
- https://github.com/benletchford/systemless/issues/7637
---

![Spacestation Pheta 2.7 gameplay](https://assets.systemless.org/catalogue/media/sha256/37/379cf10b34040d5e52b8ec95abfb4075343425a76f9ab8bde5c75f5c88b65430.png)

Spacestation Pheta 2.7 is a classic Macintosh multi-screen climbing and
puzzle-action platformer by Tad Woods (T&T Software). Navigate girders, ladders,
and hazards to grab the key and reach the exit door before your oxygen runs out.
