---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh 68K casino-style five-card draw video poker game by Daniel J.
  Gardner with custom color playing cards, betting controls, card holding, and
  credit tracking.
developer: Daniel J. Gardner
publisher: Info-Mac Archive
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: e42154eba
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive on
      Classic 68K. Places a bet (BET ONE, credits 100 to 99), deals a five-card
      hand, holds the 5 of Hearts, draws four replacement cards, and evaluates the
      completed hand across 280 frontend ticks (880 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8025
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
    - https://github.com/benletchford/systemless/issues/8025
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Freely redistributable Info-Mac archive submitted directly by author Daniel J.
      Gardner on December 25, 1994.
    notes: >-
      Original BinHex-encoded 68K Macintosh application for Draw Porker (54,379
      bytes, SHA-256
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
    - https://github.com/benletchford/systemless/issues/8025
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker
      distribution.
    notes: >-
      508-by-301 content-only Classic 68K gameplay capture showing a completed
      five-card draw hand with a held 5 of Hearts, custom color face cards, betting
      buttons, and remaining credits.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/8025
---

Draw Porker is a classic Macintosh 68K casino-style five-card draw video poker
game by Daniel J. Gardner featuring custom color playing cards, simple betting
controls, and credit tracking.

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

Choose **Bet One** or **Bet Max** to wager credits, click **Deal Draw** to deal
five cards, select any cards you want to hold, and draw replacements to complete
your hand.
