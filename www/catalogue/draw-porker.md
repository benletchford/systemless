---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  Classic Macintosh casino-style five-card video draw poker game by Daniel J.
  Gardner with betting, card holding, and animated card dealing.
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
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: "a567d08c0"
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Draw Porker BinHex archive
      on Classic 68K at 800x600. Boots cleanly to the Draw Porker window, renders
      the five card backs and betting controls, accepts BET ONE, deals five cards
      on DEAL DRAW, marks clicked cards as HELD, and draws replacement cards to
      complete the hand across 270 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7802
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
    - https://github.com/benletchford/systemless/issues/7802
    license: Shareware
    rights_holder: Daniel J. Gardner
    permission: >-
      Author-submitted Info-Mac shareware ("Save-Your-MoneyWare") distribution by
      Daniel J. Gardner (gard0048@maroon.tc.umn.edu, December 25, 1994).
    notes: >-
      Original BinHex-encoded StuffIt archive containing Draw Porker (54,379 bytes,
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
    - https://github.com/benletchford/systemless/issues/7802
    rights_holder: Daniel J. Gardner
    permission: >-
      Fresh Systemless capture from the freely redistributable Draw Porker
      Macintosh shareware distribution.
    notes: >-
      508-by-302 content-only Classic 68K gameplay capture showing a dealt
      five-card video poker hand with two cards marked HELD, active BET 1 and
      CREDITS 99 counters, and no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/draw-poker.hqx
- https://github.com/benletchford/systemless/issues/7802
---

Draw Porker is a classic Macintosh casino-style five-card video draw poker game
by Daniel J. Gardner. Place your wager with **Bet One** or **Bet Max**, deal a
five-card hand, click the cards you want to keep, and draw replacements to build
a winning poker hand.

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)
