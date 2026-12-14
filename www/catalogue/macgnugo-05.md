---
id: macgnugo-05
kind: game
title: MacGnuGo 0.5
summary: >-
  Classic Macintosh 68K freeware Go (Igo, Baduk, WeiQi) game combining a native
  Mac graphical board interface with the Free Software Foundation's GNU Go 2.6
  engine, ten strength levels, configurable board sizes, komi, and handicap.
developer: IceFlowr / Free Software Foundation
publisher: Free Software Foundation
year: 2001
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
    systemless_version: 96de775bf
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GnuGo Mac Pack 0.5 BinHex
      archive (GnuGo MacPack/MacGnuGo) on 68K. Opens File -> New, selects GnuGo as White in
      the New Game dialog, opens a 19x19 Go board, and plays three turns with Black
      stone placement and GnuGo 2.6 AI White responses across 970 frontend ticks (1,537
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7698
runtime:
  executable_path: GnuGo MacPack/MacGnuGo
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af
    size_bytes: 1417743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    - https://github.com/benletchford/systemless/issues/7698
    license: GNU GPL / Freeware
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Freeware and free software (GNU Go 2.6 engine and MacGnuGo 0.5 front end with
      source code included) submitted directly to the public Info-Mac archive by the
      author.
    notes: >-
      Original BinHex-encoded archive containing the 68K MacGnuGo 0.5 application and
      GNU Go 2.6 engine (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8cb1cc6368c0db4579811a1dfc5d4e1fc3bb8a2c0b27f25cf8fe9c1b5c5eee94
    size_bytes: 924
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7698
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Fresh Systemless capture from the freely redistributable GNU GPL / freeware
      GnuGo Mac Pack 0.5 Macintosh distribution.
    notes: >-
      400-by-400 content-only 68K gameplay capture showing MacGnuGo 0.5 mid-game on a
      19x19 board after three Black and White moves, excluding the Classic Mac menu
      bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
- https://github.com/benletchford/systemless/issues/7698
---

![MacGnuGo 0.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/8c/8cb1cc6368c0db4579811a1dfc5d4e1fc3bb8a2c0b27f25cf8fe9c1b5c5eee94.png)

MacGnuGo 0.5 (part of GnuGo Mac Pack 0.5) is a classic Macintosh 68K freeware
Go (Igo, Baduk, WeiQi) game pairing a native Macintosh graphical board with the
Free Software Foundation's GNU Go 2.6 engine. Play against GNU Go across ten
strength levels or two-player hotseat with configurable board sizes, komi,
handicaps, hints, and scoring.
