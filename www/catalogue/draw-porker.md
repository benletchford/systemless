---
id: draw-porker
kind: game
title: "Draw Porker"
summary: >-
  Classic 68k Macintosh casino-style five-card draw video poker by Dan Gardner
  with Bet One, Bet Max, card hold selection, and credit tracking.
developer: Dan Gardner
publisher: Dan Gardner
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 032dee72c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      classic 68k at 640x480 8-bit color. Boots cleanly to the Draw Porker
      table with 100 starting credits, opens the About dialog, places a max bet
      (10 credits, reducing credits to 90) to deal five cards, toggles HELD
      status on individual cards, and draws replacement cards via DEAL DRAW
      across 205 frontend ticks (805 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9159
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
    - https://github.com/benletchford/systemless/issues/9159
    license: Shareware (Info-Mac)
    rights_holder: Dan Gardner
    permission: >-
      Classic Macintosh shareware ("Save-Your-MoneyWare") submitted by the
      author (Daniel J. Gardner) to the Info-Mac Archive on 1994-12-25 with
      intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf)
      containing the classic 68k Macintosh application Draw Porker.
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
    - https://github.com/benletchford/systemless/issues/9159
    license: Shareware (Info-Mac)
    rights_holder: Dan Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless
      on classic 68k.
    notes: >-
      Content-only 508x302 screenshot of Draw Porker running on classic 68k
      showing a dealt five-card hand with two cards held and 90 credits
      remaining.
---

**Draw Porker** is a classic 68k Macintosh casino-style five-card draw video
poker game by **Dan Gardner**, distributed via the Info-Mac Archive.

Click **BET ONE** as many times as desired and then **DEAL DRAW**, or click
**BET MAX** to wager 10 credits and deal immediately. Click individual cards to
toggle **HELD**, then click **DEAL DRAW** to replace the remaining cards and
score the hand.

![Draw Porker](incoming/draw-porker/screenshot.png)
