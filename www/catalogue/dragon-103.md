---
id: dragon-103
kind: game
title: Dragon 1.0.3
summary: >-
  Classic Macintosh 68K Mah-Jongg solitaire strategy game in the genre of
  Shanghai, featuring a 144-tile stacked layout, timer, and Hall of Fame.
developer: Dragon 1.0.3 author
publisher: Info-Mac
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 3d26001c6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Dragon 1.0.3 BinHex
      archive (dragon-103.hqx) on Classic 68K (Dragon 1.03 ƒ/Dragon 1.03). Boots
      directly to the 144-tile stacked Mah-Jongg layout (Drachen), selects and
      removes a matching pair of free 6 of Bamboo tiles, reducing the remaining
      tile count from 144 to 142 while advancing the timer from 0:1 to 0:2
      across 170 frontend ticks (770 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7611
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dragon-103.hqx
    expected_sha256: 5e625efc771a229459c09c2ae74459b97a772ac8208e39af2cd3e59704ebb432
    expected_size: 90021
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dragon-103.hqx
    - https://github.com/benletchford/systemless/issues/7611
    license: Postcardware
    rights_holder: Dragon 1.0.3 author
    permission: >-
      Classic Macintosh postcardware submitted to the Info-Mac archive
      (/info-mac/game/dragon-103.hqx, June 1993 Home & School Mac collection)
      for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt 3.0 archive containing Dragon 1.0.3 for
      Classic 68K Macintosh (90,021 bytes, SHA-256
      5e625efc771a229459c09c2ae74459b97a772ac8208e39af2cd3e59704ebb432).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/dragon-103/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7611
    rights_holder: Dragon 1.0.3 author
    permission: >-
      Fresh Systemless capture from the freely redistributable Dragon 1.0.3
      Macintosh postcardware distribution.
    notes: >-
      504-by-300 content-only Classic 68K gameplay capture showing Dragon 1.0.3
      mid-game after removing a matching pair of 6 of Bamboo tiles (142 tiles
      remaining, timer 0:2), excluding the Classic Mac menu bar, window title
      bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dragon-103.hqx
- https://github.com/benletchford/systemless/issues/7611
---

Play **Dragon 1.0.3** (1993), a classic Macintosh 68K Mah-Jongg solitaire
strategy game in the genre of Shanghai. Match and remove pairs of free tiles
from the 144-tile stacked layout to clear the board against the clock.

## Getting Started

- Click any two matching free tiles (tiles with no tile on top and at least one
  free left or right edge) to remove the pair from the board.
- Watch the elapsed timer and remaining tile count in the upper-left corner.
- Use the **File** menu to start a new game or check the Hall of Fame.
