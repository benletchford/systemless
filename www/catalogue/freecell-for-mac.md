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
    license: Shareware
    rights_holder: Alberto Hung
    permission: >-
      Freely redistributable shareware submitted directly to the Info-Mac Archive by
      Alberto Hung (ahung@Telcel.Net.VE).
    notes: >-
      Original BinHex-encoded StuffIt archive (61,799 bytes, SHA-256
      a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e) containing FreeCell for Mac.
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
---

![FreeCell for Mac 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/16/16ff48ec251fec4e04c1139e14491e253c925dcb4f79698ba8d3bd670ee910e0.png)

**FreeCell for Mac 1.0** is a classic Macintosh 68K solitaire card game by
Alberto Hung (1997), built with CodeWarrior C++ and POV-Ray 3.0 graphics.

Move all 52 cards from the eight tableau stacks to the four home cells using
the four free cells as temporary storage, with automatic foundation moves and
multi-card stack movement shortcuts.
