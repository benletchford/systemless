---
id: rchess-222
kind: game
title: RChess 2.2.2
summary: >-
  Classic 1997 Macintosh 68K freeware chess program by R. D. Purves featuring
  beatable difficulty levels, a live move list, timer, and tongue-in-cheek
  humour.
developer: R. D. Purves
publisher: Info-Mac Archive
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 98058aea8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged r-chess-222.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Dismisses the startup
      credits splash screen, opens the board, Game, and Timer windows, drags the
      white e-pawn from e2 to e4, and verifies the computer reply Nf6 in the
      board and Game move list across 390 frontend ticks (990 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8245
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/r-chess-222.hqx
    expected_sha256: 7c0cb7427994edbcb34bccbb7c568e18400520b1cb338fa4c60b5c9e4bce8868
    expected_size: 148091
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/r-chess-222.hqx
    - https://github.com/benletchford/systemless/issues/8245
    license: Freeware
    rights_holder: R. D. Purves
    permission: >-
      Author-released freeware ("Is given away free, gratis, without charge, and
      for nothing. Nor are you required to pay for it.") distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive r-chess-222.hqx (148,091 bytes, SHA-256
      7c0cb7427994edbcb34bccbb7c568e18400520b1cb338fa4c60b5c9e4bce8868)
      containing RChess 2.2.2 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/rchess-222/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8245
    license: Freeware
    rights_holder: R. D. Purves
    permission: >-
      Fresh Systemless capture from the freely redistributable RChess 2.2.2
      Info-Mac archive distribution.
    notes: >-
      Classic 68K gameplay capture showing the RChess board, Game move list, and
      Timer windows after 1. e4 Nf6.
---

**RChess 2.2.2** is a 1997 Classic 68K Macintosh freeware chess program by R. D.
Purves (Dunedin, New Zealand), designed to be enjoyable and beatable at lower
levels while offering selectable difficulty, a live Game move list, and a move
timer.

Click the splash screen to open the board, then drag any white piece to make a
move; RChess responds automatically and logs each move in the **Game** window.
