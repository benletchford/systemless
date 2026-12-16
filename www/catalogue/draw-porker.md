---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh 68K casino-style video draw poker game by Dan Gardner with
  color playing cards, Bet One and Bet Max controls, click-to-hold cards, and
  credit tracking.
developer: Dan Gardner
publisher: Info-Mac
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 931fcbfa5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive on
      Classic 68K at 800x600. Boots cleanly to the table with 100 credits, accepts
      Bet Max (deducting 10 credits and dealing five color cards), toggles HELD on
      three cards (4D, 8D, AD), and draws two replacement cards on Deal/Draw while
      preserving held cards and resolving the hand across 235 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7893
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    expected_sha256: bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf
    expected_size: 54484
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
    - https://github.com/benletchford/systemless/issues/7893
    license: Shareware
    rights_holder: Dan Gardner
    permission: >-
      Explicitly distributed as Shareware ("Draw Poker is Save-Your-MoneyWare...
      please support shareware and shareware development") in the in-game About
      dialog and submitted directly by the author to Info-Mac on 25 December 1994.
    notes: >-
      Original BinHex-encoded StuffIt archive of Draw Porker (54,484 bytes,
      SHA-256 bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf).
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
    - https://github.com/benletchford/systemless/issues/7893
    rights_holder: Dan Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Draw Porker
      shareware distribution.
    notes: >-
      508-by-302 content-only Classic 68K gameplay capture showing an active
      five-card video draw poker hand with three held diamonds, Bet 10, Credits 90,
      and Bet One / Bet Max / Deal Draw buttons, with no Classic Mac menu bar,
      window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/7893
---

Draw Porker is a 1994 classic Macintosh 68K casino-style video draw poker game by
Dan Gardner. Place a wager with **Bet One** or **Bet Max**, click cards to toggle
**HELD**, and press **Deal/Draw** to draw replacement cards and build winning
poker hands.
