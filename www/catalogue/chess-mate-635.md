---
id: chess-mate-635
kind: game
title: ChessMate 6.3.5
summary: >-
  Classic Macintosh 68K chess game by Quade Publishing (Jeff Quade) featuring
  two-player mode, move notation, chess clocks, undo/redo, and customizable piece sets.
developer: Quade Publishing (Jeff Quade)
publisher: Quade Publishing
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 02fc86e6f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ChessMate 6.3.5 BinHex archive
      on Classic 68K at 800x600. Boots cleanly past the splash screen into the 8x8
      chessboard and floating status/timer window, completes drag-and-drop opening moves
      (1. e4 Nc6), and updates the turn indicator, move counter, and per-side/total
      clocks over 340 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7826
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 138077bc9d63031f3bcba7d40a5228e2c376cd17b5712a769ca1516ed60411e1
    size_bytes: 233189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chess-mate-635.hqx
    - https://github.com/benletchford/systemless/issues/7826
    license: Shareware
    rights_holder: Quade Publishing (Jeff Quade)
    permission: >-
      Author-submitted Info-Mac shareware distribution by Jeff Quade
      (jquade@bigfoot.com) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing ChessMate 6.3.5 (233,189
      bytes, SHA-256 138077bc9d63031f3bcba7d40a5228e2c376cd17b5712a769ca1516ed60411e1).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 40a97f057a2dfa0097585a1b84d7e7ab7d72a254027ed00cac675857d53c3d5d
    size_bytes: 2411
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7826
    rights_holder: Quade Publishing (Jeff Quade)
    permission: >-
      Fresh Systemless capture from the freely redistributable ChessMate 6.3.5
      Macintosh Info-Mac distribution.
    notes: >-
      307-by-305 content-only Classic 68K gameplay capture showing the 8x8 chessboard
      with rank and file labels after 1. e4 Nc6, with no Classic Mac menu bar or
      window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chess-mate-635.hqx
- https://github.com/benletchford/systemless/issues/7826
---

ChessMate 6.3.5 is a classic Macintosh 68K chess game by Quade Publishing (Jeff
Quade). Drag pieces across the 8x8 board to play two-player matches with live
per-side and total clocks, undo/redo support, and move notation tracking.

![ChessMate 6.3.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/40/40a97f057a2dfa0097585a1b84d7e7ab7d72a254027ed00cac675857d53c3d5d.png)
