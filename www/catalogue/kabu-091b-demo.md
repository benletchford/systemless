---
id: kabu-091b-demo
kind: game
title: Kabu! 0.91b Demo
summary: >-
  Classic 1994 Macintosh implementation of Oicho-Kabu, the traditional Japanese
  card game where players bet on one of five dealt piles and draw to reach a
  last-digit sum closest to nine.
developer: Morisato
publisher: Morisato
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
    systemless_version: 6931bd649
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged kabu-091b-demo.hqx archive on
      classic 68K (--prefer-classic-68k) at 640x480. Boots to the 500x302 color
      Oicho-Kabu table, clicks stack 1 (5 of Spades) to draw a 3 of Spades (total 8) and show
      the One more card? Yes/No prompt, then clicks No to stand and deal out the four
      remaining player hands across 205 frontend ticks (805 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8183
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 832f2a6ef338da9e96c8b6750b48abca23e3d21aec27d9752702ec9f8ae55016
    size_bytes: 36915
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/kabu-091b-demo.hqx
    - https://github.com/benletchford/systemless/issues/8183
    license: Freeware
    rights_holder: Morisato
    permission: >-
      Author-submitted demo uploaded by morisato@che.ncsu.edu to the Info-Mac Archive
      on 6 June 1994 for public redistribution.
    notes: >-
      Original BinHex-encoded archive kabu-091b-demo.hqx (36,915 bytes, SHA-256
      832f2a6ef338da9e96c8b6750b48abca23e3d21aec27d9752702ec9f8ae55016) containing Kabu!
      0.91b Demo for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5c1d32728a62e4544cbf6b2ebe6b2a7f0feba27a3703d4615c1851f5bb0f7627
    size_bytes: 2588
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8183
    rights_holder: Morisato
    permission: >-
      Fresh Systemless capture from the freely redistributable Kabu! 0.91b Demo
      Info-Mac archive distribution.
    notes: >-
      500-by-302 content-only Classic 68K gameplay capture showing Kabu! 0.91b Demo
      mid-hand with 3 of Spades dealt onto 5 of Spades (total 8) and the One more card?
      Yes/No prompt active.
---

![Kabu! 0.91b Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/5c/5c1d32728a62e4544cbf6b2ebe6b2a7f0feba27a3703d4615c1851f5bb0f7627.png)

**Kabu! 0.91b Demo** is a 1994 Classic Macintosh implementation of Oicho-Kabu, the
traditional Japanese card game.

Choose one of the five dealt cards to bet on, decide whether to draw a third card,
and aim for a hand whose last digit is as close to nine as possible.
