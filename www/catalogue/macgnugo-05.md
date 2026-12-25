---
id: macgnugo-05
kind: game
title: "MacGnuGo 0.5"
summary: >-
  Classic Macintosh graphical Go (Igo / Baduk / WeiQi) board game front end to
  the Free Software Foundation's GNU Go 2.6 engine, featuring 10 strength
  levels, custom board and stone styles, and real-time status overlays.
developer: Free Software Foundation & IceFlowr
publisher: Info-Mac Archive
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 1b7251bed
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gnu-go-05.hqx archive on
      68K at 640x480 8-bit color. Boots cleanly to the menu bar, opens
      File -> New (19x19 board, komi 0.0, handicap 0), renders the wooden Go
      board with star points, and places alternating Black and White stones
      with the last-move marker across 655 frontend ticks (1212 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9171
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    expected_sha256: 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af
    expected_size: 1417743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    - https://github.com/benletchford/systemless/issues/9171
    license: Freeware / GNU GPL (Info-Mac)
    rights_holder: Free Software Foundation & IceFlowr
    permission: >-
      Author-submitted freeware and free-code release to the Info-Mac Archive
      (IceFlowr@concentric.net), explicitly stating "MacGnuGo 0.5 is freeware,
      and is free code. The source code is included. GnuGo 2.6, the engine, is
      free code as well."
    notes: >-
      Original BinHex-encoded archive gnu-go-05.hqx (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af)
      containing the GnuGo Mac Pack 0.5 (MacGnuGo 0.5 68K application and
      GnuGo 2.6 engine).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macgnugo-05/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9171
    license: Freeware / GNU GPL (Info-Mac)
    rights_holder: Free Software Foundation & IceFlowr
    permission: >-
      Captured from the unchanged gnu-go-05.hqx archive running in Systemless
      on 68K.
    notes: >-
      Content-only 400x400 screenshot of MacGnuGo 0.5 running on 68K showing a
      19x19 Go board with alternating Black and White stones and the last-move
      marker.
---

**MacGnuGo 0.5** (distributed in the **GnuGo Mac Pack 0.5**) is a classic
Macintosh graphical front end for playing Go (Igo / Baduk / WeiQi) powered by
the Free Software Foundation's **GNU Go 2.6** engine.

Choose **New** from the **File** menu to configure board size, komi, handicap,
and players, then click intersections on the board to place stones.

![MacGnuGo 0.5](incoming/macgnugo-05/screenshot.png)
