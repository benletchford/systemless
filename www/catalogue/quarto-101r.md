---
id: quarto-101r
kind: game
title: Quarto! 1.01r
summary: >-
  Classic Macintosh 68K adaptation of the abstract strategy board game Quarto! by
  Alan Weiss. Take turns choosing pieces for your opponent to place on a 4x4 grid
  and be the first to claim a line of four sharing any attribute.
developer: Alan Weiss
publisher: Info-Mac
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 987b30dc7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Quarto! 1.01r BinHex archive
      (quarto-101r.hqx) on Classic 68K. Selects Player on the "Who should start?" dialog,
      opens the 4x4 Quarto! board, and completes multiple alternating turns choosing
      pieces for the computer and placing pieces on the board across 480 frontend ticks
      (1,075 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7617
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
    sha256: 0a7b0076fc2f5ffc903f845ebcee5c49f4ae3052867e4eb6530a4ed197ed4852
    size_bytes: 158384
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/quarto-101r.hqx
    - https://github.com/benletchford/systemless/issues/7617
    license: Freeware
    rights_holder: Alan Weiss
    permission: >-
      Freeware with freely available source code, submitted directly by the author
      Alan Weiss (apdoo@research.att.com) to the Info-Mac archive
      (/info-mac/game/brd/quarto-101r.hqx, April 1996) for public redistribution.
    notes: >-
      Original BinHex-encoded archive containing Quarto! 1.01r for Classic 68K
      Macintosh (158,384 bytes, SHA-256
      0a7b0076fc2f5ffc903f845ebcee5c49f4ae3052867e4eb6530a4ed197ed4852).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 48aef1f793770f6e14bf1c24556e385dbb35990bf184c741ce28ef07b92587e4
    size_bytes: 1678
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7617
    rights_holder: Alan Weiss
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Quarto! 1.01r
      Macintosh distribution.
    notes: >-
      500-by-330 content-only Classic 68K gameplay capture showing Quarto! 1.01r
      mid-game with five pieces placed on the 4x4 board and the next piece selected for
      placement, excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/quarto-101r.hqx
- https://github.com/benletchford/systemless/issues/7617
---

![Quarto! 1.01r gameplay](https://assets.systemless.org/catalogue/media/sha256/48/48aef1f793770f6e14bf1c24556e385dbb35990bf184c741ce28ef07b92587e4.png)

Play **Quarto! 1.01r** (1996) by Alan Weiss, a classic Macintosh 68K adaptation of
the abstract strategy board game. Each of the 16 pieces has four binary
attributes—round or rectangular, tall or squat, white or grey, and plain or
dotted—and on every turn you choose which piece your opponent must place next.

## Getting Started

- Choose **Computer**, **Player**, or **Random** on the opening **Who should
  start?** dialog.
- Click one of the remaining pieces on the left or right side of the board to hand
  it to the computer, then click an empty square on the 4×4 grid to place the
  highlighted piece the computer gives you.
- Click **Claim Victory!** whenever four pieces in a row, column, or diagonal
  share at least one attribute.
