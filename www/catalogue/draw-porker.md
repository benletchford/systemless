---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic 1994 Macintosh 68K casino-style five-card draw video poker game by
  Daniel J. Gardner featuring full-color playing cards, Bet One and Bet Max
  controls, hold selection, and credit tracking.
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
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1b8a0de7f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Boots Draw Porker to the
      five-card video poker table with 100 credits, deducts 10 credits and deals
      five color cards on BET MAX, toggles HELD labels on selected cards, and
      draws replacements for unheld cards on DEAL/DRAW across 245 frontend ticks
      (845 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8232
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: incoming
    path: catalogue/incoming/draw-porker/draw-poker.hqx
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    - https://github.com/benletchford/systemless/issues/8232
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Freeware uploaded directly by the author Daniel J. Gardner
      (gard0048@maroon.tc.umn.edu) on 25 December 1994 to the Info-Mac Archive
      for public distribution.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing the 68K Draw Porker application.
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
    - https://github.com/benletchford/systemless/issues/8232
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Gameplay screenshot captured directly from Draw Porker running in
      Systemless and cropped to the game window.
---

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

**Draw Porker** is a classic 1994 Macintosh 68K casino-style five-card draw
video poker game by Daniel J. Gardner.

Start with 100 credits and click **BET ONE** or **BET MAX** to wager and deal
five full-color playing cards. Click any cards you want to keep to toggle their
**HELD** indicator, then click **DEAL DRAW** to replace the remaining cards and
resolve your hand.
