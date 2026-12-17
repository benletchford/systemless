---
id: mac-life-20
kind: game
title: MacLife 2.0
summary: >-
  Classic 1997 Macintosh implementation of Conway's Game of Life on a 9x9
  cellular automaton grid with interactive cell placement, Start/Stop controls, and
  adjustable simulation speed.
developer: Nancy J Giguere
publisher: Nancy J Giguere
year: 1997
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
    systemless_version: c8bd2473f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-life-20.hqx archive on
      classic 68K (--prefer-classic-68k) at 640x480. Boots to the 272x312 MacLife window,
      places a 5-cell Conway's Game of Life glider on the 9x9 grid, clicks Start to
      disable Start and evolve the glider to the next generation across 214 frontend ticks
      (812 guest ticks) with zero budget-exhausted frames, and stops cleanly via Stop.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8185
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
    sha256: c8763806e6f83b33d445377fbd916d8f854b2adb18573f9b9ff0d54f1cef10a0
    size_bytes: 83638
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-life-20.hqx
    - https://github.com/benletchford/systemless/issues/8185
    license: Freeware
    rights_holder: Nancy J Giguere
    permission: >-
      Author-submitted release uploaded by gigue001@gold.tc.umn.edu to the Info-Mac
      Archive on 25 June 1997 for public redistribution.
    notes: >-
      Original BinHex-encoded archive mac-life-20.hqx (83,638 bytes, SHA-256
      c8763806e6f83b33d445377fbd916d8f854b2adb18573f9b9ff0d54f1cef10a0) containing MacLife 2.0
      for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 248a399d3d6000e7cea84ebcba97955bf24616df05cf2aa4064a89611735b7af
    size_bytes: 1621
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8185
    rights_holder: Nancy J Giguere
    permission: >-
      Fresh Systemless capture from the freely redistributable MacLife 2.0 Info-Mac
      archive distribution.
    notes: >-
      272-by-312 content-only Classic 68K gameplay capture showing MacLife 2.0
      actively evolving a Conway's Game of Life glider on the 9x9 grid.
---

![MacLife 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/24/248a399d3d6000e7cea84ebcba97955bf24616df05cf2aa4064a89611735b7af.png)

**MacLife 2.0** is a 1997 Classic Macintosh implementation of Conway's Game of
Life by Nancy J Giguere.

Click cells on the 9x9 grid to place live organisms, choose a pace from the
Speed menu, and press **Start** to watch patterns evolve generation by
generation.
