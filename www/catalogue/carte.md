---
id: carte
kind: game
title: Carte
summary: >-
  Classic Macintosh 68K UNO-style color card game by Art Min supporting up to
  seven computer opponents, configurable finish scores, action cards, and sound
  effects.
developer: Art Min
publisher: Info-Mac Archive
year: 1993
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
    systemless_version: f05fd766b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Carte BinHex archive on Classic
      68K (--prefer-classic-68k). Launches into the Carte setup dialog, clicks OK to
      deal 7-card hands to Player, Maki, and Carolyn with Yellow 6 on the discard pile,
      double-clicks Yellow 2 (Y2) to play it, and completes Maki's Yellow Draw Two (YD)
      response and Carolyn's two-card draw across 620 frontend ticks (1,220 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8049
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 23422650a973922fc728605a9334ad1eaea340dda24ff67226dc517019482aad
    size_bytes: 315804
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/carte.hqx
    - https://github.com/benletchford/systemless/issues/8049
    license: Freeware
    rights_holder: Art Min
    permission: >-
      Freely redistributable Info-Mac Archive freeware release submitted by author
      Art Min (MIT, August 1993).
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Carte (315,804 bytes,
      SHA-256 23422650a973922fc728605a9334ad1eaea340dda24ff67226dc517019482aad).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 36a35faa64dc8c64727a19e55e5e17706e5b7c0cb721d66877461aa8455a01e4
    size_bytes: 6174
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8049
    rights_holder: Art Min
    permission: Fresh Systemless capture from the freely redistributable Carte distribution.
---

**Carte** is a 1993 classic Macintosh UNO-style color card game by Art Min.

Configure up to seven computer opponents and a target finish score, then match
colors or numbers, play Reverse, Draw Two, and Wild Draw Four cards, and race to
empty your hand first.

![Carte gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/36/36a35faa64dc8c64727a19e55e5e17706e5b7c0cb721d66877461aa8455a01e4.png)
