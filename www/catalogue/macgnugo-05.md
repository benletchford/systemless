---
id: macgnugo-05
kind: game
title: MacGnuGo 0.5
summary: >-
  Classic Macintosh freeware Go board game frontend for the Free Software
  Foundation's GNU Go 2.6 engine, supporting 10 AI strength levels, customizable
  board sizes, komi, handicap, hints, and scoring.
developer: IceFlowr / Free Software Foundation
publisher: Free Software Foundation / Info-Mac
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Board
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 1792499cb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gnu-go-05.hqx archive on
      Classic 68K. Verifies clean startup into the MacGnuGo menu bar, opening
      File -> New to configure and launch a 19x19 Go board, and placing six
      alternating Black and White stones with last-move indicators across 630
      frontend ticks (1,187 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8639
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
    - https://github.com/benletchford/systemless/issues/8639
    license: Freeware / Free Software (Info-Mac distribution)
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Submitted directly by the author to the Info-Mac Archive as freeware and
      free code (with source code included) alongside the Free Software
      Foundation's GNU Go 2.6 engine.
    notes: >-
      Original BinHex archive gnu-go-05.hqx (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af)
      containing GnuGo MacPack/MacGnuGo and GnuGo_anymac.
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
    - https://github.com/benletchford/systemless/issues/8639
    license: Freeware / Free Software (Info-Mac distribution)
    rights_holder: IceFlowr / Free Software Foundation
    permission: >-
      Captured from the unchanged gnu-go-05.hqx archive running in Systemless.
---

![MacGnuGo 0.5 gameplay](incoming/macgnugo-05/gameplay.png)

**MacGnuGo 0.5** (from the GnuGo Mac Pack) is a classic Macintosh freeware Go
(Igo, Baduk, WeiQi) frontend powered by the Free Software Foundation's GNU Go
2.6 engine. Play against the computer across 10 strength levels, play two-player
games, watch GNU Go play itself, configure board size, komi, and handicap, and
inspect real-time dragon status, moyo, hints, and scoring.
