---
id: space-gypsy
kind: game
title: Space Gypsy 1.0.1
summary: >-
  Classic Macintosh 256-color space shoot-em-up by Jake Beal (Syzygy Cult) in the
  tradition of Space Invaders, featuring planetary backdrops, waves of alien
  saucers, and an arsenal of upgradeable weaponry.
developer: Jake Beal
publisher: Syzygy Cult
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: df646e318
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Space Gypsy 1.0.1 BinHex
      archive on Classic 68K at 8-bit 256-color depth. Boots cleanly to the rendered Space
      Gypsy title menu, clicks PLAY to reach Level 1 (Earth), dismisses the level banner
      with Space, and renders active combat with moving saucers, enemy bolts, player
      ship firing yellow shots, and live HUD across 640 frontend ticks (1027 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7779
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 883c805d39b78c0fb411e099ce4f3f5f5f22dcea0e765bb120d8fc02a71f3af0
    size_bytes: 2090396
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-gypsy-101.hqx
    - https://github.com/benletchford/systemless/issues/7779
    license: Freeware
    rights_holder: Jake Beal (Syzygy Cult)
    permission: "Author-submitted Info-Mac freeware distribution by Jake Beal (ajjjbeal@mainelink.net, Syzygy Cult): \"More FreeWare from the Syzygy Cult!\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat (68K/PPC) Space
      Gypsy 1.0.1 application, Game Sprites, and Game Sounds (2,090,396 bytes, SHA-256
      883c805d39b78c0fb411e099ce4f3f5f5f22dcea0e765bb120d8fc02a71f3af0).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: dc5506be1027fb4bf93e50a1ce4bd777208ba0012b876c83d00b881eda94b4c9
    size_bytes: 39753
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7779
    rights_holder: Jake Beal (Syzygy Cult)
    permission: >-
      Fresh Systemless capture from the freely redistributable Space Gypsy 1.0.1
      Macintosh freeware distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing Level 1 above
      Earth with invading green saucers, enemy plasma bolts, the Space Gypsy ship firing a
      stream of yellow shots, bottom weapon/score HUD, and no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-gypsy-101.hqx
- https://github.com/benletchford/systemless/issues/7779
---

Space Gypsy 1.0.1 is a Classic Macintosh 256-color space shoot-em-up by Jake
Beal (Syzygy Cult). Pilot your merchant starship out of the Solar System
against waves of invading alien saucers with a variety of weapons and
rendered planetary backdrops.

![Space Gypsy 1.0.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/dc/dc5506be1027fb4bf93e50a1ce4bd777208ba0012b876c83d00b881eda94b4c9.png)
