---
id: chriss-tic-tac-toe-10
kind: game
title: Chris's Tic-Tac-Toe 1.0
summary: >-
  Classic Macintosh fat binary Tic-Tac-Toe game by Christopher Lee Chin,
  featuring 3D neon red X and blue O graphics, sound effects, background music, and an
  unbeatable computer opponent.
developer: Christopher Lee Chin
publisher: Christopher Lee Chin
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 922a219c3
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Chris's Tic-Tac-Toe 1.0 BinHex
      archive (Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT) on PowerPC at 800x600. Boots to the
      startup dialog, dismisses on OK, opens the 312x312 3D Tic-Tac-Toe board, starts a new
      game via File -> New Game, and plays five alternating moves (placing glowing red
      X and blue O pieces across center, top-left, top-right, bottom-left, and
      bottom-right squares) across 532 frontend ticks (932 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7748
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 922a219c3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chris's Tic-Tac-Toe 1.0 BinHex
      archive (Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT) on Classic 68K at 800x600. Dismisses the
      startup dialog, starts a new game via File -> New Game, and plays five
      alternating moves across 532 frontend ticks (1,098 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7748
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
    sha256: 7d5d6842ebba995d51862abe50eaa066652f85811bd48e8cf9bacc5f1b6293a4
    size_bytes: 169822
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chriss-tic-tac-toe-10.hqx
    - https://github.com/benletchford/systemless/issues/7748
    license: Shareware
    rights_holder: Christopher Lee Chin
    permission: >-
      Author-submitted Info-Mac shareware distribution (submitted by Christopher Lee
      Chin, ChrisC800@aol.com, 16 July 1995).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat binary (PowerPC and
      Classic 68K) Tic-Tac-Toe 1.0 application (169,822 bytes, SHA-256
      7d5d6842ebba995d51862abe50eaa066652f85811bd48e8cf9bacc5f1b6293a4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8aaadc3eac48f48d26ff3cc436258afc223e688843e19d82a86f4f1ba092ffb6
    size_bytes: 21792
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7748
    rights_holder: Christopher Lee Chin
    permission: >-
      Fresh Systemless capture from the freely redistributable Chris's Tic-Tac-Toe
      1.0 Macintosh shareware distribution.
    notes: >-
      312-by-312 content-only PowerPC gameplay capture showing the 3D neon
      Tic-Tac-Toe board mid-game with glowing red X and blue O pieces placed, excluding the
      Classic Mac menu bar and window frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chriss-tic-tac-toe-10.hqx
- https://github.com/benletchford/systemless/issues/7748
---

![Chris's Tic-Tac-Toe 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/8a/8aaadc3eac48f48d26ff3cc436258afc223e688843e19d82a86f4f1ba092ffb6.png)

Chris's Tic-Tac-Toe 1.0 is a 1995 fat binary Macintosh Tic-Tac-Toe game by
Christopher Lee Chin featuring 3D neon red X and blue O pieces, stereo sound
effects, MOD background music, and an unbeatable computer opponent.
