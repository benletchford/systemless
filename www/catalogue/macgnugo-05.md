---
id: macgnugo-05
kind: game
title: MacGnuGo 0.5
summary: >-
  Classic Macintosh GUI front-end for the Free Software Foundation's GNU Go 2.6
  engine (GnuGo Mac Pack 0.5), supporting 19x19 Go games against GNU Go or a
  human opponent with 10 engine strength levels, hints, and live moyo and dragon
  status display.
developer: Free Software Foundation / MacGnuGo author
publisher: Info-Mac Archive
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 00fc9e74a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GnuGo Mac Pack 0.5 BinHex
      archive (GnuGo MacPack/MacGnuGo) on Classic 68K at 800x600. Boots cleanly,
      opens File -> New game setup dialog, renders the 19x19 Go board, and
      places 8 alternating Black and White stones with last-move indicator
      across 472 frontend ticks (1,039 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7756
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
    - https://github.com/benletchford/systemless/issues/7756
    license: GPL / Freeware
    rights_holder: Free Software Foundation and MacGnuGo author
    permission: >-
      Author-submitted Info-Mac freeware and free software distribution
      (IceFlowr@concentric.net): "MacGnuGo 0.5 is freeware, and is free code.
      The source code is included. GnuGo 2.6, the engine, is free code as well."
    notes: >-
      Original BinHex-encoded StuffIt archive containing MacGnuGo 0.5 and
      GnuGo_anymac (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af).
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
    - https://github.com/benletchford/systemless/issues/7756
    rights_holder: Free Software Foundation and MacGnuGo author
    permission: >-
      Fresh Systemless capture from the freely redistributable GnuGo Mac Pack
      0.5 freeware/GPL distribution.
    notes: >-
      398-by-398 content-only Classic 68K gameplay capture showing an
      in-progress 19x19 Go game with Black and White stones placed on the board
      and the last-move marker, excluding the Classic Mac menu bar and window
      frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
- https://github.com/benletchford/systemless/issues/7756
---

![MacGnuGo 0.5 gameplay](incoming/macgnugo-05/gameplay.png)

MacGnuGo 0.5 (GnuGo Mac Pack 0.5) is a 2000 Classic Macintosh graphical
front-end for the Free Software Foundation's GNU Go 2.6 engine. Start a new game
from the File menu to play Go (Igo, Baduk, WeiQi) against GNU Go across 10
strength levels or against another human player, with configurable board size,
komi, handicap, move hints, and live moyo and dragon status overlays.
