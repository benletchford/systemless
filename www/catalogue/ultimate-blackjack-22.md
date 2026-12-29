---
id: ultimate-blackjack-22
kind: game
title: Ultimate Blackjack 2.2
summary: >-
  Classic Macintosh 68K six-player casino blackjack game and strategy trainer by
  Matt Duggan featuring strategy hints, card-counting practice, outcome histograms,
  and genetic-algorithm AI experiments.
developer: Matt Duggan (KT Enterprises)
publisher: Info-Mac Archive
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 0a6a44400
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Ultimate Blackjack 2.2 BinHex
      archive on Classic 68K (--prefer-classic-68k). Launches into the six-player
      blackjack table, confirms Position 3 (Lucky, $500 bankroll), places a $5 bet, deals
      hands to all six seats and the dealer with strategy hints, clicks Hit on 3 of Clubs
      and 10 of Clubs to draw 9 of Clubs, and resolves the full round against the
      dealer across 915 frontend ticks (1,510 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8045
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 0320675552d6c2199d36d73c6aee1adc52275fef74efaba2d32c9af647d0ccde
    size_bytes: 571081
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/ultimate-blackjack-22.hqx
    - https://github.com/benletchford/systemless/issues/8045
    license: Shareware
    rights_holder: Matt Duggan (KT Enterprises)
    permission: >-
      Freely redistributable Info-Mac shareware distribution posted by author Matt
      Duggan (KT Enterprises).
    notes: >-
      Original BinHex-encoded archive containing Ultimate Blackjack 2.2 (571,081
      bytes, SHA-256 0320675552d6c2199d36d73c6aee1adc52275fef74efaba2d32c9af647d0ccde).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5054d1a3fbf589ca32bdbb9598eb6bb79d8162de03d8fef9eb8934164b021014
    size_bytes: 8595
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8045
    rights_holder: Matt Duggan (KT Enterprises)
    permission: >-
      Fresh Systemless capture from the freely redistributable Ultimate Blackjack 2.2
      distribution.
---

**Ultimate Blackjack 2.2** is a 1999 classic Macintosh casino blackjack simulator
and strategy trainer by Matt Duggan (KT Enterprises).

Play at a six-seat blackjack table with animated card dealing and live strategy
hints, drill specific hand types such as pairs or soft hands, practice card
counting, and run statistical simulations or genetic-algorithm AI experiments to
evaluate blackjack strategies.

![Ultimate Blackjack 2.2 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/50/5054d1a3fbf589ca32bdbb9598eb6bb79d8162de03d8fef9eb8934164b021014.png)
