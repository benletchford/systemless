---
id: agglomeration
kind: game
title: Agglomeration
summary: >-
  Fast-paced PowerPC Macintosh pattern-matching card game for up to four players,
  where players compete simultaneously to spot matching sets across twelve
  color-coded face cards.
developer: Darryl "Bruce" Mlinar
publisher: Darryl "Bruce" Mlinar
year: 1996
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: c57964eae
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged agglomeration.hqx archive on
      PowerPC at 800x600. Boots cleanly through the registration notice dialog, starts a
      4-player game via File -> New, completes all four player name and avatar
      selections, and deals the 12-card color pattern-matching board across 534 frontend ticks
      (498 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8389
runtime:
  executable_path: Agglomeration ƒ/Agglomeration
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 7274012aca85c53bdfae188163523ba5e69b2461922ca878bfdab1540dcee5dd
    size_bytes: 282751
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/agglomeration.hqx
    - https://github.com/benletchford/systemless/issues/8389
    license: Shareware
    rights_holder: Darryl "Bruce" Mlinar
    permission: "Author-submitted classic Macintosh shareware (From: dbm6@po.cwru.edu (Bruce), Darryl \"Bruce\" Mlinar) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive agglomeration.hqx (282,751 bytes,
      SHA-256 7274012aca85c53bdfae188163523ba5e69b2461922ca878bfdab1540dcee5dd) containing
      Agglomeration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 06e8ab3182fb831649b5936b4d6e7c6e4c782ca6104560beec41f45809515e45
    size_bytes: 8450
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8389
    license: Shareware
    rights_holder: Darryl "Bruce" Mlinar
    permission: >-
      Fresh Systemless capture from the freely redistributable Agglomeration Info-Mac
      distribution.
    notes: >-
      PowerPC 582x403 content-only gameplay capture of Agglomeration showing the
      12-card pattern-matching board, four player avatars, and live score counters.
---

![Agglomeration gameplay](https://assets.systemless.org/catalogue/media/sha256/06/06e8ab3182fb831649b5936b4d6e7c6e4c782ca6104560beec41f45809515e45.png)

**Agglomeration** is a classic PowerPC Macintosh pattern-matching card game by
**Darryl "Bruce" Mlinar**.

Up to four human or computer players compete synchronously on a 12-card board,
spotting matching combinations of color, expression, and count across the cards
as quickly as possible.
