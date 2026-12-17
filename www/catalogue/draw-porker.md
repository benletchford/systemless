---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic 68K Macintosh casino-style five-card draw poker by Daniel J. Gardner
  (1994), featuring single and max betting, interactive card holds, and
  credit tracking.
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
    systemless_version: e77b97744
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive
      on classic 68K (--prefer-classic-68k). Clicks BET MAX to wager 10 credits
      (CREDITS 100 -> 90) and deal five cards (5H, 10S, 4D, 8D, AD), holds cards
      3, 4, and 5 (HELD displayed above each), and clicks DEAL DRAW to replace
      the two unheld cards with 9H and 3H, evaluate the hand, and reset for the
      next round across 220 frontend ticks (820 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8147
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
    - https://github.com/benletchford/systemless/issues/8147
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Freely redistributable classic Macintosh game uploaded directly by the
      author (Daniel J. Gardner) to the Info-Mac Archive on 25 December 1994.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing Draw Porker.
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
    - https://github.com/benletchford/systemless/issues/8147
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker
      Info-Mac distribution.
---

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

**Draw Porker** is a classic 68K Macintosh casino-style five-card draw poker
game by Daniel J. Gardner (1994).

Click **BET ONE** to wager credits incrementally or **BET MAX** to bet 10
credits and deal immediately. Click any cards you wish to keep to mark them
**HELD**, then click **DEAL DRAW** to replace the remaining cards and score
your hand.
