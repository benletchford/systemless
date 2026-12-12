---
id: reversi-unlimited
kind: game
title: Reversi Unlimited 1.0.0
summary: >-
  Classic Macintosh PowerPC Reversi (Othello) board game by Toni Lääveri
  (ColdSteel Software) with computer opponent, customizable themes, and plug-in tracker
  music.
developer: Toni Lääveri
publisher: ColdSteel Software
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 02eebdfeb
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Reversi Unlimited 1.0.0.sit
      archive (Reversi Unlimited 1.0.0/Reversi Unlimited 1.0.0) on PowerPC at 800x600.
      Renders the shareware notice, dismisses it via "Not yet" after the countdown timer,
      displays the 8x8 Reversi board (2-2), accepts a human White move that flips an
      opponent disc, and receives the computer Black reply (updating scores to 3-3) with
      zero budget-exhausted frames across 780 frontend ticks (780 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7378
runtime:
  executable_path: Reversi Unlimited 1.0.0/Reversi Unlimited 1.0.0
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: dfdabae95a1ec0d580482d6d8da8499d537dfa828a049345ea4629cf795f42ec
    size_bytes: 771415
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/r/
    - https://www.vintageapplemac.com/files/games/Reversi%20Unlimited%201.0.0.sit
    - https://github.com/benletchford/systemless/issues/7378
    rights_holder: Toni Lääveri / ColdSteel Software
    permission: "Unchanged original Macintosh StuffIt archive of Reversi Unlimited 1.0.0. Both the bundled Reversi Unlimited License and Reversi Unlimited 1.0.0 README state: \"Non-profit distribution of the software is acceptable without prior written notice, providing that the software is not modified in any way, and the complete works of the software are included in the distribution package.\""
    notes: >-
      Original StuffIt archive containing Reversi Unlimited 1.0.0, Documentation,
      Themes, Music, and Music Plugs (771,415 bytes, SHA-256
      dfdabae95a1ec0d580482d6d8da8499d537dfa828a049345ea4629cf795f42ec).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: bb4574fd7ed603f55000aa7b3b2a29e6e27b5814c4298a3a6acffcaf778f5bb7
    size_bytes: 50942
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7378
    rights_holder: Toni Lääveri / ColdSteel Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Reversi Unlimited
      1.0.0 Macintosh application.
    notes: >-
      638-by-478 content-only PowerPC gameplay capture showing the 8x8 Reversi board
      after the opening human White move and computer Black reply (3-3), excluding the
      window title bar, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/r/
- https://github.com/benletchford/systemless/issues/7378
---

![Reversi Unlimited 1.0.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/bb/bb4574fd7ed603f55000aa7b3b2a29e6e27b5814c4298a3a6acffcaf778f5bb7.png)

Play classic 8x8 Reversi against the computer or a second human player in
**Reversi Unlimited 1.0.0** (1999), Toni Lääveri's PowerPC Macintosh board game
from ColdSteel Software, featuring customizable board themes and tracker music
plug-ins.

## Controls

- **Click** any valid empty square on the 8x8 board to place a tile and flip surrounded opponent tiles
- **Game** menu — Start a new game, switch players/difficulty, or configure options
