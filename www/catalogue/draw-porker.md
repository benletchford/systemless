---
id: draw-porker
kind: game
title: "Draw Porker"
summary: >-
  Classic 68K Macintosh casino-style video draw poker game by Daniel J. Gardner
  with color playing cards, Bet One / Bet Max wagering, card holding, and
  credit tracking.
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
  screen_size:
  - 640
  - 480
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 97bb87083
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      68K at 640x480 (Draw Porker ƒ/Draw Porker). Clicks BET MAX (deducting 10
      credits from 100 to 90 and dealing five color cards), clicks the first
      card (5♥) to mark HELD, and clicks DEAL DRAW to draw four replacement
      cards and complete the hand across 225 frontend ticks (825 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9082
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
    - https://github.com/benletchford/systemless/issues/9082
    license: Freeware / Shareware (Daniel J. Gardner / Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted classic Macintosh video draw poker game
      (From: gard0048@maroon.tc.umn.edu, 25 Dec 1994) distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing the 68K application Draw Porker ƒ/Draw Porker.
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
    - https://github.com/benletchford/systemless/issues/9082
    license: Freeware / Shareware (Daniel J. Gardner / Info-Mac)
    rights_holder: Daniel J. Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless
      on 68K.
    notes: >-
      Content-only 506x300 gameplay screenshot of Draw Porker after holding a
      card and drawing a completed five-card poker hand.
---

**Draw Porker** is a classic 68K Macintosh casino-style video draw poker game
by **Daniel J. Gardner** (1994).

Starting with 100 credits, players wager with **Bet One** or **Bet Max**, click
any dealt cards they wish to hold, and click **Deal / Draw** to replace the
remaining cards and score the hand.

![Draw Porker gameplay](incoming/draw-porker/screenshot.png)
