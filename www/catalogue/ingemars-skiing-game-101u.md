---
id: ingemars-skiing-game-101u
kind: game
title: Ingemar's Skiing Game 1.0.1u
summary: >-
  Classic Macintosh 68K slalom skiing arcade game by Ingemar Ragnemalm, featuring
  single-player and multiplayer World Cup runs, practice slopes, and a built-in
  Track Editor.
developer: Ingemar Ragnemalm
publisher: Ingemar Ragnemalm
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: db6d50dcf
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Ingemar's Skiing Game 1.0.1u
      BinHex archive on Classic 68K (--prefer-classic-68k). Boots cleanly to the title
      screen, starts a new game via Game -> New game, launches the first lap at Yxbacken,
      actively skis down the slope past slalom gates and obstacles with the timer
      advancing to 1:13, and handles gate disqualification cleanly across 485 frontend
      ticks (1,042 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8120
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: ac51d0567771b0896ca4b56a3e6500a8dcecd888fccbb809c70375800d34067d
    size_bytes: 241334
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ingemars-skiing-game-101u.hqx
    - https://github.com/benletchford/systemless/issues/8120
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Freely redistributable shareware submitted directly to the Info-Mac Archive by
      Ingemar Ragnemalm (ingemar@lysator.liu.se).
    notes: >-
      Original BinHex-encoded archive ingemars-skiing-game-101u.hqx (241,334 bytes,
      SHA-256 ac51d0567771b0896ca4b56a3e6500a8dcecd888fccbb809c70375800d34067d)
      containing Ingemar's Skiing Game 1.0.1u.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4b5ef382639d83c9047706410dc394c7c7e1bc6a7fbafe2d69db1b997321f879
    size_bytes: 2004
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8120
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Fresh Systemless capture from the freely redistributable Ingemar's Skiing Game
      1.0.1u distribution.
---

![Ingemar's Skiing Game 1.0.1u gameplay](https://assets.systemless.org/catalogue/media/sha256/4b/4b5ef382639d83c9047706410dc394c7c7e1bc6a7fbafe2d69db1b997321f879.png)

**Ingemar's Skiing Game 1.0.1u** is a classic Macintosh 68K slalom skiing
arcade game by Ingemar Ragnemalm (1995), dedicated to Ingemar Stenmark.

Race down slalom courses such as Yxbacken in single-player practice,
multiplayer competitions, or World Cup mode, or design your own slopes using
the built-in Track Editor.
