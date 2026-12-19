---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic 68K Macintosh casino-style five-card draw video poker game by Daniel J.
  Gardner with single and max betting, card holding, and credit tracking.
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
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: ec9597961
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on 68K at
      512x342. Deals five cards on BET MAX (deducting 10 credits from 100 to 90), holds
      selected cards, and draws replacement cards to complete the hand across 240
      frontend ticks (840 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8401
runtime:
  executable_path: Draw Porker ƒ/Draw Porker
  screen_size:
  - 512
  - 342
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
    - https://github.com/benletchford/systemless/issues/8401
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: "Author-submitted classic Macintosh freeware game (From: gard0048@maroon.tc.umn.edu (Daniel J. Gardner), 25 Dec 1994) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf) containing the 68K
      application Draw Porker ƒ/Draw Porker.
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
    - https://github.com/benletchford/systemless/issues/8401
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker Info-Mac
      distribution.
    notes: >-
      68K 508x302 content-only gameplay capture of Draw Porker showing a dealt five-card
      hand with two held cards, BET 10, CREDITS 90, and active HOLD AND DRAW controls.
---

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

**Draw Porker** is a classic 68K Macintosh casino-style five-card draw video
poker game by **Daniel J. Gardner**.

Place single or maximum bets from your starting bankroll of 100 credits, click
cards to hold them, and draw replacements to build winning poker hands.
