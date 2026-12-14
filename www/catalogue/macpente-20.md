---
id: macpente-20
kind: game
title: MacPente 2.0
summary: >-
  Classic Macintosh 68K shareware adaptation of the abstract strategy board game
  Pente by Michael A. Black. Place stones on a 19x19 grid to align five in a row or
  capture five pairs of your opponent's stones.
developer: Michael A. Black
publisher: Info-Mac
year: 1992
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
    systemless_version: 6e749e182
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacPente 2.0 BinHex archive
      (pente.hqx) on Classic 68K. Selects Test Drive and Continue on the opening shareware
      dialogs, opens the 19x19 Pente board, and completes multiple alternating turns
      across 455 frontend ticks (1,055 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7623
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
    sha256: 5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184
    size_bytes: 36162
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
    - https://github.com/benletchford/systemless/issues/7623
    license: Shareware
    rights_holder: Michael A. Black
    permission: >-
      Shareware submitted directly by the author Michael A. Black
      (blackm@ecn.purdue.edu) to the Info-Mac archive (/info-mac/game/brd/pente.hqx, December 1992) for
      public redistribution.
    notes: >-
      Original BinHex-encoded archive containing MacPente v2.0 for Classic 68K
      Macintosh (36,162 bytes, SHA-256
      5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: a45550891047aa3955d83f7620215ca6eed0c655854f09dad13cf468f52fea54
    size_bytes: 2000
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7623
    rights_holder: Michael A. Black
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware MacPente 2.0
      Macintosh distribution.
    notes: >-
      504-by-310 content-only Classic 68K gameplay capture showing MacPente 2.0
      mid-game with six stones placed on the 19x19 board and move history logged, excluding
      the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
- https://github.com/benletchford/systemless/issues/7623
---

![MacPente 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/a4/a45550891047aa3955d83f7620215ca6eed0c655854f09dad13cf468f52fea54.png)

Play **MacPente 2.0** (1992) by Michael A. Black, a classic Macintosh 68K
adaptation of the abstract strategy board game Pente. Win by lining up five of
your stones in a row—horizontally, vertically, or diagonally—or by capturing
five pairs of your opponent's stones.

## Getting Started

- Click **Test Drive** on the opening shareware dialog, then click **Continue**
  to open the 19×19 board.
- White begins with a stone at the center `(0, 0)`. Take turns clicking
  intersections to place stones; White's second move must be placed outside the
  central 5×5 tournament box.
- Use the **Players** and **Level** menus to switch between human and computer
  opponents or adjust difficulty.
