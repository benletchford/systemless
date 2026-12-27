---
id: hiarcs-chess-demo
kind: game
title: HIARCS Chess Demo
summary: >-
  Classic Macintosh demonstration of HIARCS 1.0, the world-championship chess
  engine by Mark Uniacke and Applied Computer Concepts. Play full games against the
  computer with an opening book, move list, and game clock, or browse 120 included
  master games.
developer: Applied Computer Concepts Limited
publisher: Applied Computer Concepts Limited
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /hiarcs-chess-10-demo
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 5032b24e7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged HIARCS 1.0 Demo BinHex archive
      (HIARCS1.0DemoChess/HIARCS1.0Demo folder/HIARCS 1.0 Demo) on 68K. Dismisses the
      startup demonstration dialog, plays 1. e2-e4 e7-e6 and 2. d2-d4 d7-d5 against the
      engine with opening book recognition (C00-C19 French Defence), move list updates,
      and active game clock across 748 frontend ticks (1,348 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7521
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 7cc1f7cb9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged hiarcs-chess-10-demo.hqx
      archive on classic 68K (HIARCS1.0DemoChess/HIARCS1.0Demo folder/HIARCS 1.0
      Demo). Verifies launching, dismissing the demonstration dialog, dragging
      white pawns (1. e2-e4, 2. d2-d4), and receiving AI replies (1... e7-e6,
      2... d7-d5, C00-C19 French Defence) with live move list and clocks across
      745 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8522
runtime:
  executable_path: HIARCS1.0DemoChess/HIARCS1.0Demo folder/HIARCS 1.0 Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 371537e36a7a1938bd4757b7c9821b33a4ea2296d6780187304ee67ee653d8b3
    size_bytes: 981819
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/hiarcs-chess-10-demo.hqx
    - https://github.com/benletchford/systemless/issues/7521
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/hiarcs-chess-10-demo.hqx
    - https://github.com/benletchford/systemless/issues/8522
    license: Demo
    rights_holder: Applied Computer Concepts Limited
    permission: Freely redistributable feature- and strength-limited demonstration version of
      HIARCS 1.0 for Macintosh, submitted directly to the Info-Mac Stanford archives by Richard
      A. Fowell.
    notes: Original BinHex archive containing HIARCS1.0DemoChess/HIARCS1.0Demo folder/HIARCS 1.0
      Demo (981,819 bytes, SHA-256 371537e36a7a1938bd4757b7c9821b33a4ea2296d6780187304ee67ee653d8b3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 72cd32131a24d225c3bead8831e8d500a5f3721cea4e3f511f917d2d24ad8d73
    size_bytes: 7126
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7521
    rights_holder: Applied Computer Concepts Limited
    permission: >-
      Fresh Systemless capture from the freely redistributable HIARCS 1.0 Demo
      Macintosh application.
    notes: >-
      580-by-358 content-only gameplay capture of HIARCS Championship Chess Demo
      (v1.0) on 68K showing the chessboard, move list (1. e2-e4 e7-e6, 2. d2-d4 d7-d5),
      opening book identification (C00-C19 French Defence), and game clocks, with no
      Classic Mac menu bar, window title bar, or host UI.
- id: capture-hiarcs-chess-10-demo
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/hiarcs-chess-demo/hiarcs-chess-10-demo.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8522
    license: Commercial Demo (freely redistributable)
    rights_holder: Applied Computer Concepts Limited
    permission: Captured from the unchanged hiarcs-chess-10-demo.hqx archive running in Systemless.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/hiarcs-chess-10-demo.hqx
- https://github.com/benletchford/systemless/issues/7521
---

![HIARCS Chess Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/72/72cd32131a24d225c3bead8831e8d500a5f3721cea4e3f511f917d2d24ad8d73.png)

Play **HIARCS Chess Demo** (v1.0, 1995), the classic Macintosh demonstration of
**Applied Computer Concepts Limited**'s championship chess engine. Play full
games against HIARCS with opening-book recognition, move notation, and a live
game clock, or inspect the 120 included games and positions.

## Getting Started

- Click **OK** on the demonstration notice to begin.
- Drag any white piece to its destination square to make your move; HIARCS
  responds automatically and records both moves in the notation panel.
- Use the **Game**, **Level**, and **Options** menus to start a new game,
  adjust time controls, or explore analysis features.
