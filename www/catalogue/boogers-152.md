---
id: boogers-152
kind: game
title: Boogers 1.5.2
summary: >-
  Quirky classic 68K Macintosh arcade game where you pilot a booger-fueled tank,
  catching falling boogers while avoiding side hits and shooting down flying
  magnets.
developer: Mark Kornweibel
publisher: Mark Kornweibel
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 7d7e7684a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged boogers-152.hqx archive on
      Classic 68K at 800x600. Boots cleanly to the title screen, starts a new game via Game
      -> New Game, fires with Space, catches a falling booger, and increments the
      score from 0 to 10 across 640 frontend ticks (1,212 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8409
runtime:
  executable_path: boogers1.5.2ƒ/BOOGERS! 1.5.2
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 31c80d93767575924aee33dc826cba957c9aee15f4e5bd47b1bc6f77c099ebf9
    size_bytes: 192847
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/boogers-152.hqx
    - https://github.com/benletchford/systemless/issues/8409
    license: Freeware
    rights_holder: Mark Kornweibel
    permission: "Author-submitted classic Macintosh freeware (From: mark@actIII.com, Mark Kornweibel: \"Since I've made so much money on Boogers, it is now FREEWARE.\") distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive boogers-152.hqx (192,847 bytes, SHA-256
      31c80d93767575924aee33dc826cba957c9aee15f4e5bd47b1bc6f77c099ebf9) containing
      BOOGERS! 1.5.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c6d8b46b614e93b40d4103cea7d65027aec041c01768814511f3340a271832a0
    size_bytes: 5201
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8409
    license: Freeware
    rights_holder: Mark Kornweibel
    permission: >-
      Fresh Systemless capture from the freely redistributable Boogers 1.5.2 Info-Mac
      distribution.
    notes: >-
      Classic 68K 460x280 content-only gameplay capture of Boogers 1.5.2 showing the
      tank, brick wall, fuel bar, and live score counter at 10.
---

![Boogers 1.5.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/c6/c6d8b46b614e93b40d4103cea7d65027aec041c01768814511f3340a271832a0.png)

**Boogers 1.5.2** is a classic 68K Macintosh arcade game by **Mark Kornweibel**,
originally created in 1993 and updated and released as freeware in 1998.

Catch falling boogers in your booger-fueled tank to keep your fuel up and build
your score, avoid getting hit on the side, and shoot down the automatic flying
magnet when it appears.
