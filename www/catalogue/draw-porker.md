---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh 68K color casino-style 5-card video draw poker game by
  Daniel J. Gardner featuring Bet One and Bet Max wagering, click-to-hold card
  selection, and credit tracking.
developer: Daniel J. Gardner
publisher: Daniel J. Gardner
year: 1994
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
    systemless_version: 682136461
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive
      (draw-poker.hqx) on Classic 68K. Boots to the 508x302 color poker table
      with 100 starting credits, bets max (10 credits, reducing credits to 90)
      to deal five color cards (5H, 10S, 4D, 8D, AD), clicks 4D, 8D, and AD to
      toggle HELD indicators, and clicks DEAL DRAW to replace the two unheld
      cards (9H, 3H) while retaining the three held diamonds and completing the
      hand across 440 frontend ticks (1,040 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7600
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    expected_sha256: bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf
    expected_size: 54379
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    - https://github.com/benletchford/systemless/issues/7600
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted classic Macintosh game explicitly uploaded by Daniel J.
      Gardner (gard0048@maroon.tc.umn.edu) to the Info-Mac archive on 25
      December 1994 for public redistribution.
    notes: >-
      Original BinHex-encoded archive containing Draw Porker for Classic 68K
      Macintosh (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/draw-porker/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7600
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker
      Macintosh application.
    notes: >-
      508-by-302 content-only Classic 68K gameplay capture showing Draw Porker
      mid-hand after betting max (BET 10, CREDITS 90) and holding three diamonds
      (4D, 8D, AD) before drawing replacement cards, excluding the Classic Mac
      menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/7600
---

Play **Draw Porker** (1994), **Daniel J. Gardner's** classic Macintosh 68K color
casino-style 5-card video draw poker game. Place your wager with **BET ONE** or
**BET MAX**, click cards to toggle **HELD** status, and press **DEAL DRAW** to
draw replacement cards and build winning poker hands.

## Getting Started

- Click **BET ONE** to wager a single credit or **BET MAX** to wager 10 credits
  and immediately deal a 5-card hand.
- Click any dealt card to toggle **HELD** above it.
- Click **DEAL DRAW** to replace unheld cards and score the finished hand.
- Use the **Game Options** and **Game** menus to adjust gameplay settings or
  start a fresh session.
