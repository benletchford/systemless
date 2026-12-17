---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic 1994 Macintosh casino-style five-card draw video poker game by Daniel J.
  Gardner with color playing cards, single-credit and max-bet controls, card holding,
  and credit tracking.
developer: Daniel J. Gardner
publisher: Daniel J. Gardner
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 7c8c44b9f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      classic 68K (--prefer-classic-68k) at 640x480. Places a 1-credit bet (credits
      100 to 99), deals a five-card hand, holds cards 1 (5 of Hearts) and 3 (4 of
      Diamonds), and draws three replacement cards to complete the hand across 255
      frontend ticks (855 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8181
runtime:
  screen_size:
  - 640
  - 480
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
    - https://github.com/benletchford/systemless/issues/8181
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted freeware uploaded by Daniel J. Gardner
      (gard0048@maroon.tc.umn.edu) to the Info-Mac Archive for public redistribution.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf) containing
      Draw Porker for 68K Macintosh.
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
    - https://github.com/benletchford/systemless/issues/8181
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker Info-Mac
      archive distribution.
    notes: >-
      508-by-302 content-only Classic 68K gameplay capture showing Draw Porker
      mid-hand in HOLD AND DRAW state with 5 of Hearts and 4 of Diamonds held,
      BET 1, and CREDITS 99.
---

![Draw Porker gameplay](incoming/draw-porker/screenshot.png)

**Draw Porker** is a 1994 Classic Macintosh casino-style five-card draw video poker
game by Daniel J. Gardner.

Place a single-credit or max bet, deal five cards, click cards to hold them, and
draw replacements to build winning poker hands and grow your credit bankroll.
