---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic 68K Macintosh casino-style five-card video draw poker game with
  betting controls, card holding, redraws, and credit tracking.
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
    systemless_version: 7746d14a2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive
      on 68K. Places a bet with BET ONE, deals five cards, holds three diamond
      cards (4, 8, A), draws replacement cards, and completes the hand with
      updated credit count across 334 frontend ticks (934 guest ticks) and zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8021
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
    - https://github.com/benletchford/systemless/issues/8021
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Freely redistributable Info-Mac freeware archive submitted directly by
      author Daniel J. Gardner in December 1994.
    notes: >-
      Original BinHex-encoded 68K Macintosh application for Draw Porker (54,379
      bytes, SHA-256 bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf).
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
    - https://github.com/benletchford/systemless/issues/8021
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker
      distribution.
    notes: >-
      508-by-302 content-only 68K gameplay capture showing a dealt five-card
      hand with three held diamond cards, active BET ONE / BET MAX / DEAL DRAW
      controls, and credit counter.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/8021
---

Draw Porker is a classic 68K Macintosh casino-style five-card video draw poker
game by Daniel J. Gardner, featuring 100 starting credits, single and maximum
bet buttons, click-to-hold cards, and redraws.

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

Click **BET ONE** or **BET MAX** to wager credits, click **DEAL DRAW** to deal
five cards, click individual cards to toggle **HELD**, and click **DEAL DRAW**
again to draw replacements and settle the hand.
