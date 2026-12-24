---
id: bob-vs-the-aliens-121
kind: game
title: Bob vs The Aliens 1.2.1
summary: >-
  1997 Classic Macintosh side-scrolling action platformer by Laurie Murphy
  (Foxchange Productions). Take control of secret agent Bob with an energy gun
  and battle aliens, UFOs, and monsters infiltrating an underground base on
  Earth.
developer: Laurie Murphy (Foxchange Productions)
publisher: Foxchange Productions
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: Bob 1.2.1/Bob vs The Aliens
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 0db6e3c5a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bob-121.hqx archive on
      68K (Bob 1.2.1/Bob vs The Aliens). Boots cleanly to the Foxchange
      Productions title dialog, advances past the shareware reminder (Not Yet)
      to the main menu, enters side-scrolling gameplay on clicking Play, and
      responds to keyboard movement (Right arrow) and energy gun firing (Space)
      with level scrolling, enemies, UFOs, and lives HUD across 1,125 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8970
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
    expected_sha256: fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de
    expected_size: 714052
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
    - https://github.com/benletchford/systemless/issues/8970
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: >-
      Author-submitted shareware release uploaded directly to the Info-Mac
      archive by Laurie Murphy (rmurphy@ruralnet.net.au).
    notes: >-
      Original BinHex-encoded archive bob-121.hqx (714,052 bytes, SHA-256
      fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de),
      containing Bob vs The Aliens 1.2.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bob-vs-the-aliens-121/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8970
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: >-
      Captured from the unchanged bob-121.hqx archive running in Systemless.
---

![Bob vs The Aliens 1.2.1 gameplay](incoming/bob-vs-the-aliens-121/screenshot.png)

**Bob vs The Aliens 1.2.1** is a 1997 Classic Macintosh side-scrolling action
platformer written in Future BASIC by Laurie Murphy of Foxchange Productions.
Take control of secret agent Bob, wield stolen alien energy-gun technology, and
fight through an underground alien base filled with UFOs, guards, and monsters.
