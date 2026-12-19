---
id: droids-15
kind: game
title: Droids 1.5
summary: >-
  Classic Macintosh Daleks-inspired strategy game where you outwit waves of
  advancing androids across textured arenas using clever positioning and teleports.
developer: Quarter Note Software
publisher: Quarter Note Software
year: 2003
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 83a8f872f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged droids-15.hqx archive on
      PowerPC at 800x600. Boots cleanly to the 256-color display prompt, plays the intro
      sequence, dismisses the shareware notice, starts a new game via File -> New Game, and
      responds to numeric keypad movement (6, 6, 8) by advancing the player and all
      five androids across 1,360 frontend ticks (1,342 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8413
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 83a8f872f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged droids-15.hqx archive on
      Classic 68K at 800x600 across 1,360 frontend ticks (1,942 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8413
runtime:
  executable_path: Droids 1.5 ƒ/Droids 1.5
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e930db703a0736e087969eff35a01eaa6ed12418afaf9948575007f42836ff90
    size_bytes: 1141284
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/droids-15.hqx
    - https://github.com/benletchford/systemless/issues/8413
    license: Shareware
    rights_holder: Quarter Note Software
    permission: >-
      Classic Macintosh shareware strategy game (Droids 1.5, © Copyright 2003,
      Quarter Note Software — Diane Wirth & James Shaw) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded StuffIt archive droids-15.hqx (1,141,284 bytes, SHA-256
      e930db703a0736e087969eff35a01eaa6ed12418afaf9948575007f42836ff90) containing the
      fat PowerPC/68K application Droids 1.5 ƒ/Droids 1.5.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d0cdf8009ec520d0561508ea5632771ebea703aca0acf6d3e923067f699bce7a
    size_bytes: 21543
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8413
    license: Shareware
    rights_holder: Quarter Note Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Droids 1.5 Info-Mac
      shareware distribution.
    notes: >-
      PowerPC 640x460 content-only gameplay capture of Droids 1.5 showing the
      textured arena, five pursuing androids, player character, and score/month status bar.
---

![Droids 1.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/d0/d0cdf8009ec520d0561508ea5632771ebea703aca0acf6d3e923067f699bce7a.png)

**Droids 1.5** is a classic Macintosh Daleks-inspired strategy game by
**Quarter Note Software** (Diane Wirth and James Shaw), released as shareware
in 2003 for PowerPC and 68K Macs.

Move across the grid using the numeric keypad to lure pursuing androids into
colliding with one another, clearing wave after wave of increasingly capable
droids to become the Savior of Terra.
