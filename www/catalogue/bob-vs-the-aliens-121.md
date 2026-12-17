---
id: bob-vs-the-aliens-121
kind: game
title: Bob vs The Aliens 1.2.1
summary: >-
  Classic Macintosh 68K side-scrolling action platformer by Laurie Murphy
  (Foxchange Productions), where secret agent Bob battles underground alien invaders with
  an energy gun and futuristic suit.
developer: Laurie Murphy
publisher: Foxchange Productions
year: 1997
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
    systemless_version: 4b3c375e2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bob vs The Aliens 1.2.1 BinHex
      archive on Classic 68K (--prefer-classic-68k). Boots cleanly to the Foxchange
      Productions title dialog, dismisses the shareware registration prompt via Not Yet,
      starts gameplay via Play, and responds to ArrowRight movement and Space energy-gun
      firing with level scrolling across 1,235 frontend ticks (1,825 guest ticks) and
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8106
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de
    size_bytes: 714052
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
    - https://github.com/benletchford/systemless/issues/8106
    license: Shareware
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: >-
      Freely redistributable shareware ($10 US registration) submitted directly to
      the Info-Mac Archive by author Laurie Murphy (rmurphy@ruralnet.net.au).
    notes: >-
      Original BinHex-encoded StuffIt archive (714,052 bytes, SHA-256
      fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de) containing the Classic 68K
      application Bob vs The Aliens 1.2.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 6dac7a76fc59b3724b1a7aa238335a783bb4f3045872001cdef2b80df6c92472
    size_bytes: 2802
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8106
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: >-
      Fresh Systemless capture from the freely redistributable Bob vs The Aliens
      1.2.1 distribution.
---

![Bob vs The Aliens 1.2.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/6d/6dac7a76fc59b3724b1a7aa238335a783bb4f3045872001cdef2b80df6c92472.png)

**Bob vs The Aliens 1.2.1** is a classic Macintosh side-scrolling action
platformer by Laurie Murphy (Foxchange Productions, 1997), programmed in Future
BASIC.

Take control of secret agent Bob armed with an energy gun and alien-tech suit
as you infiltrate an underground alien base, battle hostile soldiers and
monsters, and fight to stop the surviving invaders.
