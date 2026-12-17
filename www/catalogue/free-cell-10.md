---
id: free-cell-10
kind: game
title: FreeCell for Macintosh 1.0
summary: >-
  Classic 1997 Macintosh FreeCell solitaire card game by Alberto Hung with
  full-color playing cards, POV-Ray 3.0 face-card artwork, automatic home-cell plays, and
  multi-card move shortcuts.
developer: Alberto Hung
publisher: Alberto Hung
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: e82b73470
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged free-cell-10.hqx archive on
      classic 68K (--prefer-classic-68k) at 640x480. Moves the Ace of Hearts to a home
      cell (triggering automatic home-cell moves for Ace of Diamonds and Ace of Spades),
      plays 2 of Hearts onto the home cell, moves King of Spades to a free cell, and
      stacks 9 of Diamonds onto 10 of Spades across 348 frontend ticks (948 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8175
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e
    size_bytes: 61799
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
    - https://github.com/benletchford/systemless/issues/8175
    license: Shareware
    rights_holder: Alberto Hung
    permission: >-
      Author-submitted shareware ($10) uploaded by Alberto Hung (ahung@Telcel.Net.VE)
      to the Info-Mac Archive for public redistribution.
    notes: >-
      Original BinHex-encoded archive free-cell-10.hqx (61,799 bytes, SHA-256
      a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e) containing FreeCell
      for Macintosh 1.0 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 065bb42a1cf3094ecd8821315f790002ab36a076312be6c6eeecf9bbed1ff862
    size_bytes: 16802
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8175
    rights_holder: Alberto Hung
    permission: >-
      Fresh Systemless capture from the freely redistributable FreeCell for Macintosh
      1.0 Info-Mac shareware distribution.
    notes: >-
      614-by-420 content-only Classic 68K gameplay capture showing FreeCell for
      Macintosh 1.0 mid-hand with King of Spades in a free cell, three home cells started (2
      of Hearts, Ace of Diamonds, Ace of Spades), and 9 of Diamonds stacked onto 10 of
      Spades.
---

![FreeCell for Macintosh 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/06/065bb42a1cf3094ecd8821315f790002ab36a076312be6c6eeecf9bbed1ff862.png)

**FreeCell for Macintosh 1.0** is a 1997 Classic Macintosh solitaire card game by
Alberto Hung featuring full-color cards, POV-Ray 3.0 rendered face-card artwork,
and automatic home-cell moves.

Move all 52 cards from the eight tableau stacks to the four home cells by building
ascending suited piles from Ace to King, using the four free cells as temporary
storage and alternating-color descending sequences on the tableau.
