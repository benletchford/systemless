---
id: world-championship-checkers-lite
kind: game
title: World Championship Checkers Lite 1.0
summary: >-
  Classic PowerPC Macintosh checkers (draughts) game by Ed Trice and Gil Dodgen
  (Infinite Loop Software), featuring a 200,000-position opening book, deep endgame
  databases, and a strong championship-caliber AI engine.
developer: Ed Trice and Gil Dodgen
publisher: Infinite Loop Software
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
    systemless_version: 5d906d8df
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged
      world-championship-checkers-lite.hqx archive on PowerPC (--prefer-powerpc) at 800x600. Dismisses the Infinite
      Loop Software splash screen, renders the 8x8 checkerboard and sidebar cleanly, and
      plays two full turns (dragging Black pieces with immediate White AI responses)
      across 950 frontend ticks (950 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8346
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
    sha256: bd5426d99a7c84745f1cf42edcfb7db3fd62684a13bb7111a250e90d33f136a5
    size_bytes: 4258544
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/world-championship-checkers-lite.hqx
    - https://github.com/benletchford/systemless/issues/8346
    license: Freeware
    rights_holder: Infinite Loop Software (Ed Trice and Gil Dodgen)
    permission: >-
      Author-submitted classic Macintosh freeware ("visit-ware") distributed via the
      Info-Mac Archive; in-game notice explicitly grants free redistribution via CD,
      online download, or any other method.
    notes: >-
      Original BinHex-encoded archive world-championship-checkers-lite.hqx (4,258,544
      bytes, SHA-256 bd5426d99a7c84745f1cf42edcfb7db3fd62684a13bb7111a250e90d33f136a5)
      containing World Championship Checkers Lite Release 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 96a9245ba65f0a210b96d61eebc6ec96663d4a49cf0a97bc19d66850d1077125
    size_bytes: 24170
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8346
    license: Freeware
    rights_holder: Infinite Loop Software (Ed Trice and Gil Dodgen)
    permission: >-
      Fresh Systemless capture from the freely redistributable World Championship
      Checkers Lite 1.0 Info-Mac freeware distribution.
    notes: >-
      PowerPC 712x578 content-only gameplay capture of World Championship Checkers
      Lite 1.0 after two full turns against the AI engine.
---

![World Championship Checkers Lite 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/96/96a9245ba65f0a210b96d61eebc6ec96663d4a49cf0a97bc19d66850d1077125.png)

**World Championship Checkers Lite 1.0** is a classic PowerPC Macintosh checkers
(draughts) game by Ed Trice and Gil Dodgen (Infinite Loop Software). It bundles
a 200,000-position opening book drawn from historic master games, an endgame
database, and a configurable deep-search engine.

Click the splash screen to open the board, then drag your Black pieces to play
against the White AI opponent.
