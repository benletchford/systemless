---
id: the-25th-square
kind: game
title: The 25th Square
summary: >-
  Classic 1995 Macintosh 5x5 Lights-Out-style logic puzzle by Jussi Hakala where
  every click toggles a five-square cross until all 25 squares on the board are
  filled.
developer: Jussi Hakala
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 0c83d2ac1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 25thSquare102.cpt archive
      on Classic 68K. Verified boot, the in-app About freeware notice (Jussi
      Hakala, 1995), File -> New Game, four cross-pattern board clicks
      (updating moves to 4, squares to 14, and the elapsed timer to 00:00:04),
      and the Pause (Command-P) overlay across 400 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9721
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/25thSquare102.cpt
    expected_sha256: 270c9f7827ccf3fca3dddf5cd6b66e9118fe972196b104e7d9c8692b8d1d53b7
    expected_size: 79232
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/25thSquare102.cpt
    - https://github.com/benletchford/systemless/issues/9721
    license: Freeware
    rights_holder: Jussi Hakala
    permission: >-
      Freeware distribution as stated in the in-app About dialog ("This program
      is freeware, but if you like this game and want to send me money, then go
      ahead." — Jussi Hakala, ©1995 Jussi Hakala).
    notes: >-
      Original Compact Pro archive 25thSquare102.cpt (79,232 bytes, SHA-256
      270c9f7827ccf3fca3dddf5cd6b66e9118fe972196b104e7d9c8692b8d1d53b7)
      containing the Classic 68K Macintosh application The 25th Square by Jussi
      Hakala.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-25th-square/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9721
    license: Freeware
    rights_holder: Jussi Hakala
    permission: >-
      Captured from the unchanged 25thSquare102.cpt archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 390x280 screenshot of The 25th Square running on Classic 68K
      mid-puzzle, showing 14 green squares placed on the 5x5 grid after 4 moves
      with the timer and Pause button visible.
---

![The 25th Square gameplay screenshot showing 14 green squares placed on the 5x5 puzzle grid with timer and move counters](incoming/the-25th-square/screenshot.png)

*The 25th Square* is a 1995 Macintosh freeware logic puzzle written by **Jussi
Hakala**.

Choose **File -> New Game** to start, then click any cell on the 5x5 board to
toggle a five-square cross centered on that cell: empty cells are filled with
green squares and already-filled cells are cleared. Fill all 25 squares to
solve the board, or click **Pause** (**Command-P**) to pause the timer.
