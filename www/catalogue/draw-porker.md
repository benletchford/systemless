---
id: draw-porker
kind: game
title: "Draw Porker"
summary: >-
  Classic Macintosh casino-style five-card video draw poker by Daniel J.
  Gardner with single and max betting, card holding, and credit tracking.
developer: Daniel J. Gardner
publisher: Daniel J. Gardner
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 512
  - 342
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 85e6a325d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      Classic 68K. Boots cleanly to the five-card poker table with 100 credits,
      accepts BET ONE (credits decrement to 99), deals a five-card hand
      (5H 10S 4D 8D AD), toggles HELD on selected cards, and draws replacement
      cards (9H 3H JD) through GAME OVER across 450 frontend ticks (1,050 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9111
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    - https://github.com/benletchford/systemless/issues/9111
    license: Freeware (Daniel J. Gardner / Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted classic Macintosh casino draw poker game
      (From: gard0048@maroon.tc.umn.edu, Daniel J. Gardner, 25 December 1994)
      distributed via the Info-Mac Archive with non-commercial redistribution
      permitted.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing the 68K Macintosh application Draw Porker.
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
    - https://github.com/benletchford/systemless/issues/9111
    license: Freeware (Daniel J. Gardner / Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 512x322 gameplay screenshot of Draw Porker mid-hand showing
      five dealt cards with two cards held, BET 1, CREDITS 99, and the BET ONE,
      BET MAX, and DEAL DRAW controls.
---

**Draw Porker** is a classic Macintosh casino-style five-card video draw poker
game by **Daniel J. Gardner**, submitted to the Info-Mac Archive in December
1994.

Start with 100 credits, place a single or maximum wager, click cards to hold
them after the deal, and draw replacements to build a winning poker hand.

![Draw Porker gameplay](incoming/draw-porker/screenshot.png)
