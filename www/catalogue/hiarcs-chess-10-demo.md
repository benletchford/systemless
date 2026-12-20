---
id: hiarcs-chess-10-demo
kind: game
title: HIARCS Championship Chess Demo 1.0
summary: >-
  Classic Macintosh demonstration edition of the world-championship HIARCS
  chess engine, featuring an interactive 68K chessboard, opening book
  recognition, move list, clocks, and 120 included games.
developer: Applied Computer Concepts Limited
publisher: Applied Computer Concepts Limited
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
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
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/hiarcs-chess-10-demo.hqx
    expected_sha256: 371537e36a7a1938bd4757b7c9821b33a4ea2296d6780187304ee67ee653d8b3
    expected_size: 981819
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/hiarcs-chess-10-demo.hqx
    - https://github.com/benletchford/systemless/issues/8522
    license: Commercial Demo (freely redistributable)
    rights_holder: Applied Computer Concepts Limited
    permission: >-
      Official feature- and strength-limited demonstration version of HIARCS
      1.0 Championship Chess submitted to the Info-Mac archive for public
      redistribution.
    notes: >-
      Original BinHex archive hiarcs-chess-10-demo.hqx (981,819 bytes, SHA-256
      371537e36a7a1938bd4757b7c9821b33a4ea2296d6780187304ee67ee653d8b3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/hiarcs-chess-10-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8522
    license: Commercial Demo (freely redistributable)
    rights_holder: Applied Computer Concepts Limited
    permission: >-
      Captured from the unchanged hiarcs-chess-10-demo.hqx archive running in
      Systemless.
---

![HIARCS Championship Chess Demo 1.0 gameplay](incoming/hiarcs-chess-10-demo/gameplay.png)

**HIARCS Championship Chess Demo 1.0** is the official 1995 Macintosh
demonstration release of Applied Computer Concepts' renowned HIARCS chess
program. Although strength- and feature-limited compared to the commercial
edition, the demo plays full games of chess with opening book recognition,
live game clocks, move notation, and 120 included games and positions.
