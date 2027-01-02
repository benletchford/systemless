---
id: draw-porker
kind: game
title: "Draw Porker"
summary: >-
  1994 classic 68K Macintosh casino-style five-card video draw poker game by
  Daniel J. Gardner, featuring illustrated playing cards, Bet One / Bet Max
  wagering, card holding, and credit tracking.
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
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 55c890b59
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx BinHex
      archive on 68K. Verified startup into the Draw Porker window, betting 10
      credits via BET MAX (credits 100 to 90), dealing five cards, toggling
      HELD on three cards, and drawing replacement cards via DEAL DRAW across
      240 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9825
artifacts:
- id: archive
  role: archive
  format: opaque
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
    - https://github.com/benletchford/systemless/issues/9825
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Freely redistributable Freeware submitted directly by Daniel J. Gardner
      (University of Minnesota) to the public Info-Mac archive on December 25,
      1994.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing Draw Porker for 68K Macintosh.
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
    - https://github.com/benletchford/systemless/issues/9825
    license: Freeware
    rights_holder: Daniel J. Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless
      on 68K.
    notes: >-
      508-by-302 content-only screenshot of Draw Porker running on 68K, showing
      a dealt five-card hand with three diamonds marked HELD, BET 10, CREDITS
      90, and the BET ONE, BET MAX, and DEAL DRAW controls.
---

![Draw Porker gameplay screenshot showing five dealt cards with three diamonds marked HELD, BET 10, CREDITS 90, and wagering controls](incoming/draw-porker/screenshot.png)

*Draw Porker* is a 1994 classic 68K Macintosh casino-style five-card video draw
poker game by Daniel J. Gardner. Players wager credits using *Bet One* or
*Bet Max*, click cards to hold them, and draw replacements to build winning
poker hands.
