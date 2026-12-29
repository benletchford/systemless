---
id: 3d-brick-bash-20
kind: game
title: "3D Brick Bash! 2.0"
summary: >-
  Classic PowerPC Macintosh 3D Breakout arcade game by M. Diamond, where you
  move a 3D paddle across the floor of a brick-lined chamber to smash overhead
  bricks across Easy, Normal, and Difficult modes.
developer: "M. Diamond"
publisher: "M. Diamond"
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 919dd6beb
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (3d-brick-bash-20-ppc.hqx, 3D Brick Bash! 2.0) on PowerPC at 800x600.
      Boots cleanly, accepts the 256-color prompt, opens difficulty selection,
      starts a new game via File -> New Game (#Balls = 3), renders the 3D brick
      chamber, ceiling bricks, and responsive 3D paddle with zero
      budget-exhausted frames across 455 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9505
runtime:
  executable_path: "3d Brick Bash! 2 folder/3d Brick Bash! 2"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-brick-bash-20-ppc.hqx
    expected_sha256: fe3f0283235ee9549e2a4d87378f5c3f43b81a26a1bd27d3b181ddd46980f56c
    expected_size: 254920
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-brick-bash-20-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9505
    license: Freeware
    rights_holder: "M. Diamond"
    permission: >-
      Author-submitted freeware release (From: M Diamond <mtdiamond@home.com>)
      distributed via the Info-Mac Archive (/info-mac/game/3d-brick-bash-20-ppc.hqx)
      with explicit redistribution grant: "OK to redistribute, including Info-Mac
      CD archives."
    notes: >-
      Original BinHex archive 3d-brick-bash-20-ppc.hqx (254,920 bytes, SHA-256
      fe3f0283235ee9549e2a4d87378f5c3f43b81a26a1bd27d3b181ddd46980f56c),
      containing the PowerPC-native 3d Brick Bash! 2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-brick-bash-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9505
    license: Freeware
    rights_holder: "M. Diamond"
    permission: >-
      Fresh Systemless capture from the unchanged 3d-brick-bash-20-ppc.hqx
      archive.
    notes: >-
      Content-only capture of 3D Brick Bash! 2.0 in active gameplay on PowerPC,
      showing the 3D brick chamber, overhead bricks, score panel, and 3D paddle.
---

![3D Brick Bash! 2.0 gameplay screenshot showing the 3D brick chamber and paddle](incoming/3d-brick-bash-20/screenshot.png)

*3D Brick Bash! 2.0* is a 1999 PowerPC-native freeware 3D Breakout arcade game
for classic Macintosh by M. Diamond. Viewed from inside a perspective brick
chamber, you slide a 3D paddle across the floor to bounce balls into rows of
overhead bricks across Easy/Child, Normal, and Difficult modes.

## Controls

- Use **File → New Game** to start a new game and **Game → Difficulty** to
  choose Easy/Child, Normal, or Difficult.
- Move the mouse to position the 3D paddle across the floor of the chamber.
