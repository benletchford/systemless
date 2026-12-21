---
id: draw-porker
kind: game
title: Draw Porker
summary: >-
  1994 classic Macintosh casino-style five-card draw video poker game by
  Daniel J. Gardner, featuring bet controls, card holding, and custom
  illustrated court cards.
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
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: b35355995
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged draw-poker.hqx archive on
      Classic 68K. Verifies clean startup to the five-card video poker table
      with 100 starting credits, clicking BET ONE (credits 100 to 99), clicking
      DEAL/DRAW to deal five cards, clicking a card to mark it HELD, and
      clicking DEAL/DRAW again to keep the held card and draw four replacement
      cards with custom court-card artwork and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8621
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
    - https://github.com/benletchford/systemless/issues/8621
    license: Freeware (Info-Mac distribution)
    rights_holder: Daniel J. Gardner
    permission: >-
      Submitted directly by the author (gard0048@maroon.tc.umn.edu) to the
      Info-Mac Archive on 25 December 1994 for public distribution.
    notes: >-
      Original BinHex archive draw-poker.hqx (54,379 bytes, SHA-256
      bd947ae9efacba813f64aad2e4a8a30f62cf73224f21e9e27a59fb907ed17bcf).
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
    - https://github.com/benletchford/systemless/issues/8621
    license: Freeware (Info-Mac distribution)
    rights_holder: Daniel J. Gardner
    permission: >-
      Captured from the unchanged draw-poker.hqx archive running in Systemless.
---

![Draw Porker gameplay](incoming/draw-porker/gameplay.png)

**Draw Porker** is a 1994 classic Macintosh casino-style five-card draw video
poker game by Daniel J. Gardner. Starting with 100 credits, you place single or
maximum bets, deal five cards, click individual cards to hold them, and draw
replacements to build winning poker hands.
