---
id: gravity-balls-10
kind: game
title: Gravity Balls 1.0
summary: >-
  Classic Macintosh 68K physics arcade game by Aaron Davidson (Silicon Creek
  Software) in which players use mouse repulsion to keep a moving ball balanced inside
  an ever-shrinking yellow target rectangle for eight seconds per level.
developer: Aaron Davidson
publisher: Silicon Creek Software
year: 1995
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
    systemless_version: 256b170e7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Gravity Balls 1.0 BinHex
      archive (GravityBalls1.0 folder/Gravity Balls) on 68K at 800x600. Boots to the Gravity
      Balls splash screen, dismisses into the 256-color tiled playfield, advances the
      yellow countdown bar while the ball is inside the target rectangle, and repels the
      ball in response to mouse movement across 120 frontend ticks (720 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7721
runtime:
  executable_path: GravityBalls1.0 folder/Gravity Balls
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5f91c23d08a9a329dd0031feb6190a83a42bcd4845f9e799286306befc273e37
    size_bytes: 186295
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/gravity-balls-10.hqx
    - https://github.com/benletchford/systemless/issues/7721
    license: Freeware
    rights_holder: Aaron Davidson / Silicon Creek Software
    permission: >-
      Freeware submitted to the public Info-Mac archive with explicit free
      redistribution permission in the bundled Gravity Balls Read Me ("Gravity Balls is FreeWare.
      It may be freely distributed, provided no money is charged for it.").
    notes: >-
      Original BinHex-encoded archive containing Gravity Balls 1.0 (186,295 bytes,
      SHA-256 5f91c23d08a9a329dd0031feb6190a83a42bcd4845f9e799286306befc273e37).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7e8a36bbf9196b93c4084cb24d460f33f083850954883f9fc2e0bd4946d62138
    size_bytes: 932
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7721
    rights_holder: Aaron Davidson / Silicon Creek Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Gravity Balls 1.0
      Macintosh distribution.
    notes: >-
      288-by-288 content-only 68K gameplay capture showing Gravity Balls 1.0
      mid-round on the blue tiled playfield with the yellow target rectangle, progressing
      countdown bar, score display, and moving ball, excluding the Classic Mac window
      chrome, menu bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/gravity-balls-10.hqx
- https://github.com/benletchford/systemless/issues/7721
---

![Gravity Balls 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/7e/7e8a36bbf9196b93c4084cb24d460f33f083850954883f9fc2e0bd4946d62138.png)

Gravity Balls 1.0 is a classic Macintosh 68K physics arcade game by Aaron
Davidson (Silicon Creek Software). Using the mouse cursor to repel the ball,
players must keep it balanced inside an ever-shrinking yellow target rectangle
for eight seconds to advance to faster, tighter levels.
