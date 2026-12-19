---
id: duck-quest-13
kind: game
title: Duck Quest 1.3
summary: >-
  Classic Macintosh top-down dungeon crawler where an armed duck explores
  fog-shrouded tile mazes, battles monsters, and tracks score, kills, and hit
  points across levels.
developer: Executive Duck Entertainment
publisher: Executive Duck Entertainment
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 66176f80e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged duck-quest-13.hqx archive
      on Classic 68K at 800x600. Boots cleanly to the dungeon window, starts a
      new game via File -> New Game (Hit points: 5), and responds to both
      numeric keypad (4, 2) and mouse click movement across 315 frontend ticks
      (882 guest ticks) with zero budget-exhausted frames, revealing new dungeon
      floor tiles and walls.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8415
runtime:
  executable_path: Duck Quest 1.3/Duck Quest 1.3
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/duck-quest-13.hqx
    expected_sha256: b60d176ea6aae56f4e565f90696acfe2e3109f1a2d13cd487f6cdb65f62cd59d
    expected_size: 392301
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/duck-quest-13.hqx
    - https://github.com/benletchford/systemless/issues/8415
    license: Freeware
    rights_holder: Executive Duck Entertainment
    permission: >-
      Classic Macintosh freeware dungeon crawler (Duck Quest 1.3 by Tony Carroll
      / Executive Duck Entertainment) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded StuffIt archive duck-quest-13.hqx (392,301 bytes,
      SHA-256 b60d176ea6aae56f4e565f90696acfe2e3109f1a2d13cd487f6cdb65f62cd59d)
      containing the Classic 68K application Duck Quest 1.3/Duck Quest 1.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/duck-quest-13/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8415
    license: Freeware
    rights_holder: Executive Duck Entertainment
    permission: >-
      Captured from the unchanged duck-quest-13.hqx archive running in
      Systemless.
---

![Duck Quest 1.3 gameplay](incoming/duck-quest-13/gameplay.png)

**Duck Quest 1.3** is a Classic Macintosh top-down dungeon crawler by Tony
Carroll (Executive Duck Entertainment). Guide an armed duck through
fog-of-war tile dungeons, uncovering rooms and corridors as you move with the
numeric keypad or mouse clicks while tracking your level, score, kills, and hit
points.
