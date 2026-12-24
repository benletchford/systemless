---
id: draw-porker
kind: game
title: "Draw Porker"
summary: >-
  Classic Macintosh casino-style five-card draw video poker game by Daniel J.
  Gardner featuring single- and max-credit betting, card holding, and custom
  color playing card artwork.
developer: Daniel J. Gardner
publisher: Daniel J. Gardner
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "Draw Porker ƒ/Draw Porker"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 000e1fd36
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      68K (Draw Porker ƒ/Draw Porker). Boots cleanly to the Draw Porker window,
      accepts BET ONE (decrementing credits from 100 to 99), deals a five-card
      hand via DEAL DRAW, marks a selected card as HELD, and draws replacement
      cards to complete the hand across 500 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8982
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    expected_sha256: bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf
    expected_size: 54379
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    - https://github.com/benletchford/systemless/issues/8982
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted freeware release uploaded directly to the Info-Mac
      archive by Daniel J. Gardner (gard0048@maroon.tc.umn.edu) on 25 December
      1994.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf),
      containing Draw Porker ƒ/Draw Porker.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/draw-porker/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8982
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless.
---

![Draw Porker gameplay](incoming/draw-porker/screenshot.png)

**Draw Porker** is a classic 68K Macintosh casino-style five-card draw video
poker game by Daniel J. Gardner. Place single or maximum credit bets, deal a
five-card hand, click cards to hold them, and draw replacements to build winning
poker hands.
