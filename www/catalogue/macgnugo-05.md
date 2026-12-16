---
id: macgnugo-05
kind: game
title: MacGnuGo 0.5
summary: >-
  Classic Macintosh 68K graphical Go (Igo, Baduk, WeiQi) game from the GnuGo Mac
  Pack, pairing a native Mac board interface with the Free Software Foundation
  GNU Go 2.6 engine.
developer: IceFlowr / Free Software Foundation
publisher: Info-Mac
year: 2001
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
    systemless_version: a810561e9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GnuGo Mac Pack 0.5 BinHex
      archive (MacGnuGo executable) on Classic 68K at 800x600. Boots cleanly to
      the menu bar, opens the New Game dialog via File -> New, starts a 19x19 Go
      board, and accepts interactive Black and White stone placements with
      last-move markers across 375 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7924
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    expected_sha256: 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af
    expected_size: 1417743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    - https://github.com/benletchford/systemless/issues/7924
    license: Freeware / GPL
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Explicitly released as freeware and free code in the Info-Mac submission
      header (IceFlowr@concentric.net): "MacGnuGo 0.5 is freeware, and is free
      code. The source code is included. GnuGo 2.6, the engine, is free code as
      well."
    notes: >-
      Original BinHex-encoded archive of GnuGo Mac Pack 0.5 (1,417,743 bytes,
      SHA-256 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af),
      containing MacGnuGo and GnuGo_anymac.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macgnugo-05/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7924
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac GnuGo
      Mac Pack 0.5 distribution.
    notes: >-
      400-by-400 content-only Classic 68K gameplay capture showing an active
      19x19 MacGnuGo 0.5 board with Black and White stones and the last-move
      marker, with no Classic Mac menu bar, window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
- https://github.com/benletchford/systemless/issues/7924
---

MacGnuGo 0.5 is a 2001 classic Macintosh graphical Go game from the GnuGo Mac
Pack, pairing a native Mac 19x19 board interface with the Free Software
Foundation GNU Go 2.6 engine. Open `File -> New` to configure board size, komi,
handicap, and players, then click intersections to place stones.
