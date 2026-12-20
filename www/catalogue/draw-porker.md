---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh 68K shareware casino-style video poker game by Dan Gardner,
  with color playing cards, Bet One and Bet Max wagering, and hold/draw play.
developer: Dan Gardner
publisher: Dan Gardner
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
    systemless_version: 77d3041bd
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      68K (Draw Porker ƒ/Draw Porker). Verifies the initial table with 100
      credits, placing a bet with BET ONE, dealing 5 cards with DEAL DRAW,
      holding a card by clicking it, and drawing replacement cards across 260
      frontend ticks (860 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8486
runtime:
  executable_path: Draw Porker ƒ/Draw Porker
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
    - https://github.com/benletchford/systemless/issues/8486
    license: Shareware
    rights_holder: Dan Gardner
    permission: >-
      Explicitly labeled shareware ("Save-Your-MoneyWare") in the in-game About
      dialog and submitted directly by author Daniel J. Gardner
      (gard0048@maroon.tc.umn.edu) to the public Info-Mac archive.
    notes: >-
      Original BinHex archive draw-poker.hqx (54,379 bytes, SHA-256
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
    - https://github.com/benletchford/systemless/issues/8486
    license: Shareware
    rights_holder: Dan Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless.
---

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

**Draw Porker** is a classic Macintosh 68K shareware casino-style video poker
game created by Dan Gardner in 1994. Start with 100 credits, wager with
**BET ONE** or **BET MAX**, deal five cards with **DEAL DRAW**, click the cards
you want to keep, and draw replacements to build a winning hand.
