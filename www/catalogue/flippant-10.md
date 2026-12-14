---
id: flippant-10
kind: game
title: Flippant 1.0
summary: >-
  Classic Macintosh territory-conversion board game by Mark Q. Maxham where
  players duplicate or leap pieces across a 7x7 grid to flip adjacent opponent
  pieces to their own colour.
developer: Mark Q. Maxham
publisher: Mark Q. Maxham
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 6e5ed11ee
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Flippant 1.0 BinHex archive
      (flippant-10.hqx) on Classic 68K. Boots cleanly into the 7x7 board window,
      enters gameplay via Flip -> Play, plays five alternating turns with piece
      duplication and opponent piece conversion updating scores from 1-1 to 5-2,
      and runs 410 frontend ticks (972 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7682
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flippant-10.hqx
    expected_sha256: e1c73fb6c45d263538f16149dbc671de1934abcba83f5ecebba2f925d76275b2
    expected_size: 58337
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flippant-10.hqx
    - https://github.com/benletchford/systemless/issues/7682
    license: Shareware
    rights_holder: Mark Q. Maxham
    permission: >-
      Shareware release submitted directly to the public Info-Mac archive
      (/info-mac/game/brd/flippant-10.hqx) by Mark Q. Maxham on 8 July 1993 with
      explicit redistribution permission: "The binary is virus-free and may be
      encluded on the CD-ROM of the archives."
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Flippant 1.0
      (58,337 bytes, SHA-256
      e1c73fb6c45d263538f16149dbc671de1934abcba83f5ecebba2f925d76275b2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/flippant-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7682
    rights_holder: Mark Q. Maxham
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Flippant
      1.0 Macintosh distribution.
    notes: >-
      324-by-244 content-only Classic 68K gameplay capture showing Flippant 1.0
      mid-game on its 7x7 board with five white pieces and two grey pieces after
      converting an adjacent opponent piece, excluding the Classic Mac menu bar
      and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flippant-10.hqx
- https://github.com/benletchford/systemless/issues/7682
---

![Flippant 1.0 gameplay](incoming/flippant-10/gameplay.png)

Flippant 1.0 is a classic Macintosh territory-conversion board game by Mark Q.
Maxham. Move a piece one square to duplicate it or leap two squares without
duplicating, converting every adjacent opponent piece to your colour until the
board is filled or no moves remain.
