---
id: dirty-dozen-101
kind: game
title: Dirty Dozen 1.0.1
summary: >-
  Classic Macintosh sliding-block puzzle collection by Nick Triantos featuring
  twelve wooden-block puzzles ranging from 43 to 263 moves.
developer: Nick Triantos
publisher: Nick Triantos
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 239130a03
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Dirty Dozen 1.0.1 BinHex archive
      (dirty-dozen-101.hqx) on Classic 68K. Boots cleanly into the 12-puzzle chooser,
      opens About Dirty Dozen, launches Puzzle 1 (242x245 content area), and executes
      three sliding-block moves (incrementing Moves from 0 to 3) across 215 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7687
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dirty-dozen-101.hqx
    expected_sha256: f40d0196ebf73c443373bc461de428aa4f1c9e4fdc82dc3b2cf2d8ea4127d582
    expected_size: 81509
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dirty-dozen-101.hqx
    - https://github.com/benletchford/systemless/issues/7687
    license: Freeware
    rights_holder: Nick Triantos
    permission: >-
      Freeware release submitted directly to the public Info-Mac and umich archives by
      Nick Triantos on 4 January 1994 ("Freeware, Copyright 1993 by Nick Triantos").
      The in-app About dialog grants non-commercial redistribution: "This game is FREE.
      Copyright © 1993 by Nick Triantos. All rights reserved. Not to be sold or
      distributed for profit without the expressed written consent of the author."
    notes: >-
      Original BinHex-encoded archive containing the Classic 68K Dirty Dozen 1.0.1
      application (81,509 bytes, SHA-256
      f40d0196ebf73c443373bc461de428aa4f1c9e4fdc82dc3b2cf2d8ea4127d582).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/dirty-dozen-101/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7687
    rights_holder: Nick Triantos
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Dirty Dozen
      1.0.1 Macintosh distribution.
    notes: >-
      242-by-245 content-only Classic 68K gameplay capture showing Dirty Dozen 1.0.1
      mid-game in Puzzle 1 after three sliding-block moves (Moves: 3, Best: 43),
      excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dirty-dozen-101.hqx
- https://github.com/benletchford/systemless/issues/7687
---

![Dirty Dozen 1.0.1 gameplay](incoming/dirty-dozen-101/gameplay.png)

Dirty Dozen 1.0.1 is a classic Macintosh sliding-block puzzle collection by Nick
Triantos. Choose from twelve wooden-block puzzles ranging from 43 to 263 optimal
moves and slide the pieces by clicking on them to manoeuvre the large square to
the bottom-right corner.
