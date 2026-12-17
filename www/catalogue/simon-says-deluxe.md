---
id: simon-says-deluxe
kind: game
title: Simon Says Deluxe
summary: >-
  Classic Macintosh 68K memory-sequence game by Seeing Specially Graphics, where
  players watch and repeat increasingly complex patterns of illuminated colored
  squares and tones across three levels and bonus rounds.
developer: Seeing Specially Graphics
publisher: Seeing Specially Graphics
year: 1999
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
    systemless_version: 35a1f02ee
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Simon Says Deluxe BinHex
      archive on Classic 68K (--prefer-classic-68k). Boots cleanly to the game board, starts
      a new game via the P button, illuminates the colored memory pads, and responds to
      pad clicks during 1st Level gameplay across 445 frontend ticks (1,045 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8108
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5b6654a5037e961b6d10775bf6bef77796c5b2a37f71ea07e74b850ad35dbc97
    size_bytes: 748117
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/simon-says-deluxe-game.hqx
    - https://github.com/benletchford/systemless/issues/8108
    license: Freeware
    rights_holder: Seeing Specially Graphics
    permission: >-
      Freely redistributable freeware submitted directly to the Info-Mac Archive by
      Seeing Specially Graphics (michaelz@awbbs.com).
    notes: >-
      Original BinHex-encoded StuffIt archive (748,117 bytes, SHA-256
      5b6654a5037e961b6d10775bf6bef77796c5b2a37f71ea07e74b850ad35dbc97) containing SimonSaysDeluxe
      game.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9f0de34732af1f68a4a448dc6dead32148a49e81f5cade50b67c87bd2160ff18
    size_bytes: 3387
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8108
    rights_holder: Seeing Specially Graphics
    permission: >-
      Fresh Systemless capture from the freely redistributable Simon Says Deluxe
      distribution.
---

![Simon Says Deluxe gameplay](https://assets.systemless.org/catalogue/media/sha256/9f/9f0de34732af1f68a4a448dc6dead32148a49e81f5cade50b67c87bd2160ff18.png)

**Simon Says Deluxe** is a classic Macintosh memory-sequence arcade game by
Seeing Specially Graphics (1999).

Watch and retrace the path and tones of the four illuminated colored squares
across three levels of 12 rounds each, plus bonus levels for players who make
it past the third level.
