---
id: connect-4-115
kind: game
title: Connect 4 1.1.5
summary: >-
  Classic Fat Binary (PowerPC and 68K) Macintosh Connect 4 game by Miles
  Michelson, featuring smooth drop animations, multiple board sizes and piece styles, undo
  support, and a multi-level computer opponent.
developer: Miles Michelson
publisher: Miles Michelson
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: de4372548
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Connect 4 v1.1.5 FAT BinHex
      archive (Connect4 v1.1.5 FAT/Connect 4 PPC v1.1.5) on PowerPC at 800x600. Boots
      directly to the 7x6 Connect 4 board, drops red pieces on column clicks with animated
      falls, and receives computer opponent replies across 800 frontend ticks (800
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7750
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: de4372548
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Connect 4 v1.1.5 FAT BinHex
      archive (Connect4 v1.1.5 FAT/Connect 4 PPC v1.1.5) on Classic 68K at 800x600. Boots
      directly to the 7x6 Connect 4 board, drops red pieces on column clicks with
      animated falls, and receives computer opponent replies across 800 frontend ticks
      (1,400 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7750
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
    sha256: b7697ec57747b791855e9cfab827508a60d8677ca8f53e50c494b126bfeb64db
    size_bytes: 137877
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/connect-4-115.hqx
    - https://github.com/benletchford/systemless/issues/7750
    license: Freeware
    rights_holder: Miles Michelson
    permission: "Author-submitted Info-Mac freeware (emailware) distribution by Miles Michelson (milesm@csua.berkeley.edu, June 1997): \"Best of all, it's free...all I ask is an email message letting me know how you like the program.\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Fat Binary (PowerPC and
      Classic 68K) Connect 4 v1.1.5 application (137,877 bytes, SHA-256
      b7697ec57747b791855e9cfab827508a60d8677ca8f53e50c494b126bfeb64db).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 51b5a15512dedeb270b109be151c7cc7d1004bfd3df5e8f761f07597d2fe9280
    size_bytes: 76773
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7750
    rights_holder: Miles Michelson
    permission: >-
      Fresh Systemless capture from the freely redistributable Connect 4 v1.1.5
      Macintosh freeware distribution.
    notes: >-
      621-by-421 content-only PowerPC gameplay capture showing an in-progress game
      against the computer opponent with red and black pieces stacked on the classic
      yellow vertical grid alongside the sidebar controls, excluding the Classic Mac menu
      bar and window frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/connect-4-115.hqx
- https://github.com/benletchford/systemless/issues/7750
---

![Connect 4 1.1.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/51/51b5a15512dedeb270b109be151c7cc7d1004bfd3df5e8f761f07597d2fe9280.png)

Connect 4 1.1.5 is a 1997 Fat Binary (PowerPC and Classic 68K) Macintosh
adaptation of the classic four-in-a-row strategy board game by Miles Michelson.
Click any column to drop your piece into the vertical grid and challenge the
computer opponent across multiple difficulty levels, board sizes, and piece
styles, or play head-to-head with two human players.
