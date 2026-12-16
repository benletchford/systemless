---
id: colorfall
kind: game
title: ColorFall 1.11
summary: >-
  Classic Macintosh falling-block puzzle game by John V. Holder where players
  position and rotate 2x2 colored blocks to match four or more of the same color
  in a row, column, diagonal, or square while handling random events like bombs
  and falling weights.
developer: John V. Holder
publisher: John V. Holder
year: 1995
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
    systemless_version: 6c96cb705
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorFall 1.11 BinHex
      archive on Classic 68K. Selects File -> New Game, moves the first 2x2
      colored block right with the right arrow key, lands the first piece cleanly
      at the bottom of the playfield, clears the second all-blue 2x2 block to
      increment SCORE from 0000000 to 0000009, and spawns the third falling
      piece with next-piece preview across 1,800 frontend ticks (2,367 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8000
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: incoming
    path: catalogue/incoming/colorfall/color-fall-111.hqx
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/color-fall-111.hqx
    - https://github.com/benletchford/systemless/issues/8000
    license: Shareware
    rights_holder: John V. Holder
    permission: >-
      Freely redistributable shareware Info-Mac archive submitted directly by
      author John V. Holder (jvholder@northcoast.com).
    notes: >-
      Original BinHex-encoded Macintosh archive for ColorFall 1.11 (154,219
      bytes, SHA-256
      37847a4d020d1b705182319bf48e142ee04f299ca15d43e4de46de71f2d35752).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/colorfall/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8000
    rights_holder: John V. Holder
    permission: >-
      Fresh Systemless capture from the freely redistributable ColorFall 1.11
      distribution.
    notes: "389-by-314 content-only Classic 68K gameplay capture showing the ColorFall playfield with a landed 2x2 block, a falling 2x2 block, the next-piece preview, LEVEL 01, and SCORE 0000009 after clearing a four-block blue match."
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/color-fall-111.hqx
- https://github.com/benletchford/systemless/issues/8000
---

ColorFall 1.11 is a classic Macintosh falling-block puzzle game by John V.
Holder. Position and rotate falling 2x2 colored blocks to align four or more
matching tiles horizontally, vertically, diagonally, or in a 2x2 square.

Choose **File → New Game** to begin, then use the arrow keys to position and
rotate falling blocks as they descend.
