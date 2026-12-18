---
id: hyper-tic-tac-toe
kind: game
title: Hyper Tic-Tac-Toe
summary: >-
  Classic 1997 Macintosh 4D (4x4x4x4) tic-tac-toe board game by Brian Nenninger
  and Vicky Sawyer (Dr. Turtle Enterprises), featuring configurable human or
  computer opponents, score tracking, and a 256-cell hypercube grid.
developer: Brian Nenninger
publisher: Dr. Turtle Enterprises
year: 1997
architectures:
- 68k
- ppc
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 08932af81
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged hyper-tic-tac-toe-10b2.hqx
      archive on Classic 68K (--prefer-classic-68k) at 800x600. Launches Hyper TTT, renders
      the 4x4x4x4 board and Score window, and completes three Player 1 (red) moves
      with Player 2 (blue) computer counter-moves across 279 frontend ticks (879 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8216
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
    sha256: 08d6a67d63a48353ef67eca9f42e7d331e0c424061f2858b324dd2dea99694d4
    size_bytes: 309227
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/hyper-tic-tac-toe-10b2.hqx
    - https://github.com/benletchford/systemless/issues/8216
    license: Freeware
    rights_holder: Brian Nenninger
    permission: >-
      Author-submitted freeware uploaded by Brian Nenninger (bwn@mail.vt.edu) to the
      Info-Mac Archive on 25 June 1997 for public redistribution.
    notes: >-
      Original BinHex-encoded archive hyper-tic-tac-toe-10b2.hqx (309,227 bytes,
      SHA-256 08d6a67d63a48353ef67eca9f42e7d331e0c424061f2858b324dd2dea99694d4) containing
      the fat (68K and PowerPC) Hyper TTT 1.0b2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1a9ab1a990201e4ce3d76c375f18fa7d1d6016ba948ec5ce5f052daf56641120
    size_bytes: 650
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8216
    rights_holder: Brian Nenninger
    permission: >-
      Fresh Systemless capture from the freely redistributable Hyper Tic-Tac-Toe
      1.0b2 Info-Mac archive distribution.
    notes: >-
      416-by-417 content-only Classic 68K gameplay capture showing the 4x4x4x4 Hyper
      Tic-Tac-Toe board mid-game with Player 1 (red) and computer Player 2 (blue) moves.
---

**Hyper Tic-Tac-Toe** (v1.0b2) is a 1997 Classic Macintosh four-dimensional
(4×4×4×4) tic-tac-toe board game programmed by Brian Nenninger with concept and
graphics by Vicky Sawyer for Dr. Turtle Enterprises.

![Hyper Tic-Tac-Toe gameplay](https://assets.systemless.org/catalogue/media/sha256/1a/1a9ab1a990201e4ce3d76c375f18fa7d1d6016ba948ec5ce5f052daf56641120.png)

Compete against another player or the built-in computer opponent across 16
linked 4×4 sub-grids, tracking wins and ties in the live Score window.
