---
id: 16-marbles-10
kind: game
title: 16 Marbles 1.0
summary: >-
  Classic Macintosh marble-jumping board puzzle by Joachim Kulla where players
  leap blue and red marbles across a twin-diamond board to clear as many marbles as
  possible.
developer: Joachim Kulla
publisher: Joachim Kulla
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
aliases:
- /16-marbles-1-0
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 06e73ca25
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged 16 Marbles 1.0 BinHex archive
      (16-marbles-10.hqx) on PowerPC. Boots cleanly into the 266x258 board window, opens
      About 16 Marbles, starts a game via Start Game, and performs marble selection
      and diagonal jumps across 227 frontend ticks (227 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7685
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 06e73ca25
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 16 Marbles 1.0 BinHex archive
      (16-marbles-10.hqx) on Classic 68K. Boots cleanly into the 266x258 board window,
      starts a game via Start Game, and performs marble selection and diagonal jumps
      across 227 frontend ticks (827 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7685
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: e07598ff4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 16-marbles-10.hqx
      archive on Classic 68K at 800x600. Boots cleanly to the 16 Marbles
      window, starts a game via Start Game, performs two consecutive marble
      jumps removing the jumped marbles and advancing Score from 0 to 20, and
      opens the About 16 Marbles dialog across 316 frontend ticks (882 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9100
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
    sha256: fccee1a4f4b643db1ecaf76a17e71cc9d406cfd30483be85dd3b572a06cca45c
    size_bytes: 706373
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/16-marbles-10.hqx
    - https://github.com/benletchford/systemless/issues/7685
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/16-marbles-10.hqx
    - https://github.com/benletchford/systemless/issues/9100
    license: Shareware
    rights_holder: Joachim Kulla
    permission: 'Shareware release submitted directly to the public Info-Mac archive (/info-mac/game/brd/16-marbles-10.hqx)
      by Joachim Kulla with explicit non-commercial redistribution permission: "Do not distribute
      for profit or on CD-ROM without my permission. (Permission granted for InfoMac CD-ROMs)"'
    notes: 'Original BinHex-encoded archive containing the FAT (PowerPC and Classic 68K) 16 Marbles
      1.0 application (706,373 bytes, SHA-256 fccee1a4f4b643db1ecaf76a17e71cc9d406cfd30483be85dd3b572a06cca45c).
      Author-submitted classic Macintosh shareware board game (From: jkusv93@www.tufvan.hv.se,
      Copyright © 1997 Joachim Kulla) distributed via the Info-Mac Archive with non-commercial
      redistribution permitted.'
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5d43b3aed4bc96b7c25ea0b26046aa8ec39673785b037c42615584059ba0a153
    size_bytes: 26502
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7685
    rights_holder: Joachim Kulla
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware 16 Marbles
      1.0 Macintosh distribution.
    notes: >-
      266-by-258 content-only PowerPC gameplay capture showing 16 Marbles 1.0
      mid-game after jumping a blue marble into the centre hole, excluding the Classic Mac
      menu bar, window title bar, and host UI.
- id: capture-16-marbles-1-0
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/16-marbles-10/16-marbles-1-0.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9100
    license: Shareware (Joachim Kulla / Info-Mac)
    rights_holder: Joachim Kulla
    permission: Captured from the unchanged 16-marbles-10.hqx archive running in Systemless on
      Classic 68K.
    notes: Content-only 266x258 gameplay screenshot of 16 Marbles 1.0 showing an active board
      after two consecutive jumps with two marbles removed and Score 20.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/16-marbles-10.hqx
- https://github.com/benletchford/systemless/issues/7685
---

![16 Marbles 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/5d/5d43b3aed4bc96b7c25ea0b26046aa8ec39673785b037c42615584059ba0a153.png)

16 Marbles 1.0 is a classic Macintosh marble-jumping puzzle game by Joachim
Kulla, distributed as a FAT binary for both PowerPC and Classic 68K Macs. Leap
blue and red marbles across the twin-diamond wooden board to clear as many
marbles as possible.
