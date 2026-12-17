---
id: poly-tile-109
kind: game
title: Poly-Tile 1.09
summary: >-
  Classic 1997 Macintosh 68K color tile-jumping puzzle game featuring 30 hexagonal
  and square board layouts, live tile and possible-move counters, and a built-in
  board editor.
developer: STH@ecl.psu.edu
publisher: Info-Mac Archive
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
    systemless_version: a7876cd9d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged poly-tile-109.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Boots to the 30-board selector
      dialog, opens a 61-tile hexagonal board (Level 3, 32 possible moves), and
      executes two click-to-jump moves reducing tiles from 61 to 57 (Move: 2,
      Possible: 28, Time: 00:02) across 200 frontend ticks (800 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8198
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-tile-109.hqx
    expected_sha256: 69a0fc3c51a659ec0371afa05f0b2ecda7b7ee898862660b1db55ca340201f7c
    expected_size: 272972
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-tile-109.hqx
    - https://github.com/benletchford/systemless/issues/8198
    license: Shareware
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Author-submitted shareware uploaded by STH@ecl.psu.edu to the Info-Mac
      Archive for public redistribution.
    notes: >-
      Original BinHex-encoded Compact Pro archive poly-tile-109.hqx (272,972 bytes,
      SHA-256 69a0fc3c51a659ec0371afa05f0b2ecda7b7ee898862660b1db55ca340201f7c)
      containing Poly-Tile 1.09 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poly-tile-109/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8198
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Fresh Systemless capture from the freely redistributable Poly-Tile 1.09
      Info-Mac archive distribution.
    notes: >-
      512-by-322 content-only Classic 68K gameplay capture showing Poly-Tile 1.09
      mid-game on a hexagonal board after two jump moves (Tile: 57, Move: 2,
      Possible: 28, Level: 3).
---

**Poly-Tile 1.09** is a 1997 Classic 68K Macintosh tile-jumping board game with
30 built-in hexagonal and square board layouts plus a custom board editor.

Choose a board from the startup grid, then click a colored tile and click a
destination space to jump over an adjacent tile and remove it. Clear the board
down to a single remaining tile in as few moves as possible.
