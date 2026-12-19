---
id: screamer-chess
kind: game
title: Screamer Chess 1.0 (build 57)
summary: >-
  Classic PowerPC Macintosh freeware chess engine and graphical board by William
  Bryant with configurable search depth, time controls, and EPD/FEN position
  support.
developer: William Bryant
publisher: Info-Mac Archive
year: 2001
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
    systemless_version: ce7b0f3be
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged screamer-chess-57.hqx archive
      on PowerPC (--prefer-powerpc) at 800x600. Boots to the Current Game chessboard,
      drags 1. e2-e4, selects Game -> Go (Computer to Move Black) to trigger the
      engine reply 1... g6, and drags 2. Ng1-f3 with automatic engine reply 2... c5
      across 806 frontend ticks (777 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8340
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/screamer-chess-57.hqx
    expected_sha256: db5961b8a4e68f96e1aae06b5eef8824156d394350cff0aab96b70064afb8713
    expected_size: 1335786
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/screamer-chess-57.hqx
    - https://github.com/benletchford/systemless/issues/8340
    license: Freeware
    rights_holder: William Bryant
    permission: >-
      Author-submitted classic Macintosh freeware chess program distributed via
      the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive screamer-chess-57.hqx (1,335,786 bytes,
      SHA-256 db5961b8a4e68f96e1aae06b5eef8824156d394350cff0aab96b70064afb8713)
      containing Screamer Chess 1.0 (build 57) for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/screamer-chess/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8340
    license: Freeware
    rights_holder: William Bryant
    permission: >-
      Fresh Systemless capture from the freely redistributable Screamer Chess
      Info-Mac archive distribution.
    notes: >-
      PowerPC 800x600 gameplay capture of Screamer Chess 1.0 (build 57) on Move 3 W
      after 1. e4 g6 2. Nf3 c5 against the computer engine.
---

![Screamer Chess gameplay](incoming/screamer-chess/gameplay.png)

**Screamer Chess 1.0 (build 57)** is a freeware PowerPC Macintosh chess engine
and graphical board by William Bryant, featuring configurable depth and time
searches, move listing, and EPD/FEN position setup.

Drag pieces on the board to make your move. To play against the computer engine,
choose **Game -> Go (Computer to Move Black)** (⌘G) after your opening move, and
adjust engine strength from the **Search** menu.
