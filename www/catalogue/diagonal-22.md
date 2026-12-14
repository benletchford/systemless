---
id: diagonal-22
kind: game
title: Diagonal 2.2
summary: >-
  Classic Macintosh 68K freeware abstract strategy board game by Guoniu Han where
  two players slide three colored pieces along a 3x3 grid and its diagonals to
  form a winning line against the Macintosh AI.
developer: Guoniu Han
publisher: Guoniu Han
year: 1997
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
    systemless_version: 93e9e4f8a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Diagonal 2.2 BinHex archive
      (Diagonal-22/Diagonal 2.2) on 68K. Dismisses the opening Your Name dialog, opens the
      3x3 Diagonal board, and plays two human piece drags with immediate Macintosh AI
      responses across 445 frontend ticks (1,045 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7702
runtime:
  executable_path: Diagonal-22/Diagonal 2.2
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 72254ba3fa0768b383df8eb507d691c85c860dbeb634f3d131d6162ca3b11d85
    size_bytes: 52341
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/diagonal-22.hqx
    - https://github.com/benletchford/systemless/issues/7702
    license: Freeware
    rights_holder: Guoniu Han
    permission: >-
      Freeware submitted directly to the public Info-Mac archive by the author Guoniu
      Han (guoniu@math.u-strasbg.fr).
    notes: >-
      Original BinHex-encoded archive containing the 68K Diagonal 2.2 application and
      documentation (52,341 bytes, SHA-256
      72254ba3fa0768b383df8eb507d691c85c860dbeb634f3d131d6162ca3b11d85).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7ad8c9fe3b30336fff0daacbf5f5f2a8fefc710b7973fb40c1cc0e90237085ea
    size_bytes: 1366
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7702
    rights_holder: Guoniu Han
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Diagonal 2.2
      Macintosh distribution.
    notes: >-
      230-by-230 content-only 68K gameplay capture showing Diagonal 2.2 mid-game
      after the first player move and Macintosh AI response, excluding the Classic Mac menu
      bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/diagonal-22.hqx
- https://github.com/benletchford/systemless/issues/7702
---

![Diagonal 2.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/7a/7ad8c9fe3b30336fff0daacbf5f5f2a8fefc710b7973fb40c1cc0e90237085ea.png)

Diagonal 2.2 is a classic Macintosh 68K freeware abstract strategy board game by
Guoniu Han. Players slide three colored pieces along a 3x3 grid and its
diagonals to align a winning row against the Macintosh AI, with configurable
speed, board options, and a note window.
