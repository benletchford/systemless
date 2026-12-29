---
id: meta-pong-10r2
kind: game
title: MetaPong 1.0r2
summary: >-
  Classic Macintosh two-player graphical Pong arcade game created with Macromedia
  Director 4.0 by MetaLogic, featuring colorful paddles, music, and keyboard
  controls.
developer: MetaLogic (Rudi Muiznieks)
publisher: MetaLogic
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: acbbf0128
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MetaPong v1.0r2 BinHex archive
      (meta-pong-10r2.hqx) on Classic 68K. Boots to the 640x480 title screen, opens the
      About and Help screens, starts a match via Play, moves both paddles with Q and L
      while the ball rallies across the court, updates the score from 00-00 to 01-00,
      and runs 510 frontend ticks (1,110 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7659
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
    sha256: 9e1bc385edb6148c5b3cf7c5a70c90f05db74cf173febe29b1f270d9ea86bc15
    size_bytes: 2993352
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/meta-pong-10r2.hqx
    - https://github.com/benletchford/systemless/issues/7659
    license: Shareware
    rights_holder: MetaLogic (Rudi Muiznieks)
    permission: >-
      Shareware release ($5.00) submitted directly by the author (dafedz@usa.net) to
      the public Info-Mac archive (/info-mac/game/arc/meta-pong-10r2.hqx) for free
      public distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing MetaPong v1.0r2 (Classic
      68K, Macromedia Director 4.0) (2,993,352 bytes, SHA-256
      9e1bc385edb6148c5b3cf7c5a70c90f05db74cf173febe29b1f270d9ea86bc15).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 859b018cdfd58c6acd7b171bd9caa749343e8a941680102968382a06610d1a46
    size_bytes: 83792
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7659
    rights_holder: MetaLogic (Rudi Muiznieks)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware MetaPong
      v1.0r2 Macintosh distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing MetaPong v1.0r2 in
      active play with Player 1 leading 01 to 00, both paddles moved, and the ball in
      play, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/meta-pong-10r2.hqx
- https://github.com/benletchford/systemless/issues/7659
---

![MetaPong 1.0r2 gameplay](https://assets.systemless.org/catalogue/media/sha256/85/859b018cdfd58c6acd7b171bd9caa749343e8a941680102968382a06610d1a46.png)

MetaPong 1.0r2 is a classic Macintosh graphical Pong game created by MetaLogic
with Macromedia Director 4.0. Two players compete on a 256-color court using
keyboard controls (`Q`/`A` for Player 1 and `P`/`L` for Player 2, with `Space`
to quit).
