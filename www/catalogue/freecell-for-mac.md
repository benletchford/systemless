---
id: freecell-for-mac
kind: game
title: FreeCell for Mac 1.0
summary: >-
  Classic Macintosh 68K FreeCell solitaire card game by Alberto Hung, featuring
  eight tableau stacks, four free cells, four home cells, automatic foundation
  moves, and POV-Ray 3.0 face-card artwork.
developer: Alberto Hung
publisher: Alberto Hung
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /free-cell-10
- /freecell-for-mac-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: c8ad3e48e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged FreeCell for Mac 1.0 BinHex
      archive on Classic 68K (--prefer-classic-68k). Boots cleanly to the dealt 8-column
      board, moves A♥ to the home cell (triggering automatic foundation moves for A♦ and
      A♠), places K♠ into a free cell, and builds 2♥ onto A♥ across 295 frontend ticks
      (895 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8112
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
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8a2926303
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged FreeCell for Mac 1.0 BinHex
      archive (FreeCell Mac/FreeCell for Mac ) on Classic 68K at 640x480. Boots directly
      to the dealt 8-column FreeCell table, moves Ace of Hearts, Ace of Diamonds, and
      Ace of Spades to the home cells, and moves 8 of Hearts from column 7 to the first
      free cell (exposing 8 of Clubs) across 350 frontend ticks (950 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7590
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
    - https://github.com/benletchford/systemless/issues/8112
    - https://github.com/benletchford/systemless/issues/8175
    - https://github.com/benletchford/systemless/issues/7590
    license: Shareware
    rights_holder: Alberto Hung
    permission: Freely redistributable shareware submitted directly to the Info-Mac Archive by
      Alberto Hung (ahung@Telcel.Net.VE).
    notes: Original BinHex-encoded StuffIt archive (61,799 bytes, SHA-256 a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e)
      containing FreeCell for Mac.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 16ff48ec251fec4e04c1139e14491e253c925dcb4f79698ba8d3bd670ee910e0
    size_bytes: 16960
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8112
    rights_holder: Alberto Hung
    permission: >-
      Fresh Systemless capture from the freely redistributable FreeCell for Mac 1.0
      distribution.
- id: capture-free-cell-10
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
    permission: Fresh Systemless capture from the freely redistributable FreeCell for Macintosh
      1.0 Info-Mac shareware distribution.
    notes: 614-by-420 content-only Classic 68K gameplay capture showing FreeCell for Macintosh
      1.0 mid-hand with King of Spades in a free cell, three home cells started (2 of Hearts,
      Ace of Diamonds, Ace of Spades), and 9 of Diamonds stacked onto 10 of Spades.
- id: capture-freecell-for-mac-10
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 599fe61e97237daf7dac774f3402662614b0ce0531b1cb8064669cea81906aa9
    size_bytes: 16496
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7590
    rights_holder: Alberto Hung
    permission: Fresh Systemless capture from the freely redistributable FreeCell for Mac 1.0
      Macintosh shareware application.
    notes: 640-by-460 content-only Classic 68K gameplay capture showing an active FreeCell deal
      with three Aces moved to the home cells and 8 of Hearts placed in the first free cell, excluding
      the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
- https://github.com/benletchford/systemless/issues/7590
---

![FreeCell for Mac 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/16/16ff48ec251fec4e04c1139e14491e253c925dcb4f79698ba8d3bd670ee910e0.png)

**FreeCell for Mac 1.0** is a classic Macintosh 68K solitaire card game by
Alberto Hung (1997), built with CodeWarrior C++ and POV-Ray 3.0 graphics.

Move all 52 cards from the eight tableau stacks to the four home cells using
the four free cells as temporary storage, with automatic foundation moves and
multi-card stack movement shortcuts.
