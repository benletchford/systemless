---
id: macchess
kind: game
title: MacChess 5.0.1
summary: >-
  Freeware master-strength PowerPC Macintosh chess program by Richard A. Fowell
  featuring a 66,000-move opening book, configurable time controls, analysis
  windows, and multiple board themes.
developer: Richard A. Fowell
publisher: Info-Mac Archive
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: d562eb86f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mac-chess-501.hqx archive on
      PowerPC (--prefer-powerpc) at 800x600. Boots to the MacChess 5.0.1 board,
      Info, Time, Opening Book, Main Line, and Moves windows, drags 1. e2-e4 with
      automatic engine reply 1... e5 (B00/C20 King's Pawn Game), and drags
      2. Ng1-f3 with automatic engine reply 2... Nc6 across 450 frontend ticks
      (450 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8342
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-chess-501.hqx
    expected_sha256: 106c8c1418ced6e138b9de1c6a158acd4c4e7cc877156f627cab64e875ca6ad9
    expected_size: 536893
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-chess-501.hqx
    - https://github.com/benletchford/systemless/issues/8342
    license: Freeware
    rights_holder: Richard A. Fowell
    permission: >-
      Author-submitted classic Macintosh freeware chess program distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive mac-chess-501.hqx (536,893 bytes, SHA-256
      106c8c1418ced6e138b9de1c6a158acd4c4e7cc877156f627cab64e875ca6ad9) containing
      MacChess 5.0.1 for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macchess/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8342
    license: Freeware
    rights_holder: Richard A. Fowell
    permission: >-
      Fresh Systemless capture from the freely redistributable MacChess 5.0.1
      Info-Mac archive distribution.
    notes: >-
      PowerPC 800x600 gameplay capture of MacChess 5.0.1 after 1. e4 e5 2. Nf3 Nc6
      showing the board, Opening Book, Info, Time, Main Line, and Moves windows.
---

![MacChess 5.0.1 gameplay](incoming/macchess/gameplay.png)

**MacChess 5.0.1** is a freeware master-strength PowerPC Macintosh chess program
by Richard A. Fowell, featuring a 66,022-move opening book, real-time evaluation
and main-line displays, configurable time controls, and multiple board themes.

Drag pieces on the board to play as White against MacChess, or adjust difficulty
and time controls from the **Level** and **Players** menus.
