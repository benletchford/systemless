---
id: spaceinvader-104
kind: game
title: SpaceInvader! 1.04
summary: >-
  Classic Macintosh 68K 256-color arcade shoot-'em-up by Hui Dong featuring 30
  fps action, bullet and laser weapons, enemy bomb ships, special warships, and
  friendly supply drops.
developer: Hui Dong
publisher: Hui Dong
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
    systemless_version: d46072fdb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SpaceInvader! 1.04 BinHex
      archive (SpaceInvader! 1.04 ƒ/SpaceInvader! 1.04) on Classic 68K at 640x480. Dismisses
      the shareware dialog into the 256-color title and enemy-legend screen, starts
      Level 1 via PLAY, moves the player cannon right with the Right Arrow key, and fires
      bullets with Spacebar while three enemy bomb ships fly overhead and drop bombs
      across 368 frontend ticks (968 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7762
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
    sha256: c84f7eb3d5a5a5e5e91543691f7fdaa69f5470ae01e49b8095c4cc9e2c725294
    size_bytes: 338548
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-invader-104.hqx
    - https://github.com/benletchford/systemless/issues/7762
    license: Shareware
    rights_holder: Hui Dong
    permission: >-
      Author-submitted Info-Mac shareware distribution by Hui Dong
      (hui@rainbow.uchicago.edu), published directly to the public Info-Mac archive on 30 July 1995 with
      the notice "SpaceInvader! is distributed as shareware. ... The game is not
      protected. Please distribute only the unregistered copy."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K
      SpaceInvader! 1.04 application (338,548 bytes, SHA-256
      c84f7eb3d5a5a5e5e91543691f7fdaa69f5470ae01e49b8095c4cc9e2c725294).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 59bce73fba68b45adfb706795d51e28f0faafab1ecb8c56b744fd36ac2b9c32c
    size_bytes: 7799
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7762
    rights_holder: Hui Dong
    permission: >-
      Fresh Systemless capture from the freely redistributable SpaceInvader! 1.04
      Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing Level 1 action
      with the player cannon firing from the right while three enemy bomb ships drop
      ordnance overhead, with no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-invader-104.hqx
- https://github.com/benletchford/systemless/issues/7762
---

![SpaceInvader! 1.04 gameplay](https://assets.systemless.org/catalogue/media/sha256/59/59bce73fba68b45adfb706795d51e28f0faafab1ecb8c56b744fd36ac2b9c32c.png)

SpaceInvader! 1.04 is a fast-paced Classic Macintosh 68K arcade shoot-'em-up by
Hui Dong. Maneuver with the arrow keys (or `[` and `]`) and fire with the space
bar to shoot down four classes of enemy bomb ships, gunships, and special
warships while catching friendly supply drops for extra lives, speed upgrades,
free bullets, and lasers.
