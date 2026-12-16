---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh 68K casino video draw poker game by Daniel J. Gardner with
  five-card deal, hold selection, draw replacement, and credit betting.
developer: Daniel J. Gardner
publisher: Info-Mac
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 3fc3f55d6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive on
      Classic 68K at 800x600. Boots cleanly to the Draw Porker window with five
      face-down cards and 100 credits, accepts BET MAX (deducting 10 credits and
      dealing five cards), marks clicked cards as HELD, replaces unheld cards on
      DEAL DRAW, and opens the About dialog cleanly across 200 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7905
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
    - https://github.com/benletchford/systemless/issues/7905
    license: Shareware
    rights_holder: Daniel J. Gardner
    permission: >-
      Directly submitted by the author (Daniel J. Gardner) to the public Info-Mac
      archive on 25 December 1994 as Save-Your-MoneyWare (voluntary shareware).
    notes: >-
      Original BinHex-encoded StuffIt archive of Draw Porker (54,379 bytes,
      SHA-256 bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf).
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
    - https://github.com/benletchford/systemless/issues/7905
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Draw Porker
      distribution.
    notes: >-
      508-by-302 content-only Classic 68K gameplay capture showing an active five-card
      draw poker hand with two cards marked HELD, BET 10, active DEAL DRAW button, and
      90 remaining credits, with no Classic Mac menu bar, window title bar, or desktop
      border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/7905
---

Draw Porker is a 1994 classic Macintosh 68K casino-style video draw poker game by
Daniel J. Gardner. Place a bet with **BET ONE** or **BET MAX**, click cards to
hold them, and press **DEAL DRAW** to draw replacements and build winning poker
hands.

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)
