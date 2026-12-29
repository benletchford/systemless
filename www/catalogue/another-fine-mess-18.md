---
id: another-fine-mess-18
kind: game
title: "Another Fine Mess 1.8"
summary: >-
  1996 classic Macintosh 68K World Builder graphic adventure by Ray Dunakin,
  the second game in the Ray's Maze series, where Fearless Frank Farley returns
  to the tangled worlds of Ray's Maze in search of treasure.
developer: "Ray Dunakin"
publisher: "Ray Dunakin"
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 6a81c7846
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Another Fine Mess 1.8
      BinHex archive (AFM/Another Fine Mess 1.8) on 68K at 800x600. Boots
      cleanly into the Entry intro screen; advancing into the Store renders the
      full black-and-white item display and instructions, and clicking the
      Canteen ($5) removes it from the shelf and prints "You now have the
      canteen. The canteen is full." across 396 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9447
runtime:
  executable_path: "AFM/Another Fine Mess 1.8"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/afm-18.hqx
    expected_sha256: 0fe5a0215c5c197542ba338ff9d58e718284478c74c4290de623bfd71f84794d
    expected_size: 1774968
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/afm-18.hqx
    - https://github.com/benletchford/systemless/issues/9447
    license: Shareware
    rights_holder: "Ray Dunakin"
    permission: >-
      Classic Macintosh shareware ($10) by Ray Dunakin (RayDunakin@aol.com)
      submitted to the Info-Mac Archive (/info-mac/game/adv/) for public
      redistribution.
    notes: >-
      Original BinHex archive afm-18.hqx (1,774,968 bytes, SHA-256
      0fe5a0215c5c197542ba338ff9d58e718284478c74c4290de623bfd71f84794d)
      containing AFM/Another Fine Mess 1.8 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/another-fine-mess-18/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9447
    license: Shareware
    rights_holder: "Ray Dunakin"
    permission: >-
      Fresh Systemless capture from the unchanged Another Fine Mess 1.8
      Info-Mac shareware distribution.
    notes: >-
      487x311 content-only 68K gameplay capture showing Another Fine Mess 1.8
      in the Store after purchasing the Canteen ($5), with the black-and-white
      item display and confirmation text.
---

![Another Fine Mess 1.8 gameplay](incoming/another-fine-mess-18/screenshot.png)

**Another Fine Mess 1.8** is a 1996 classic Macintosh World Builder graphic
adventure by Ray Dunakin and the second entry in the *Ray's Maze* series.

Return as Fearless Frank Farley to the tangled, non-linear worlds of Ray's
Maze—stock up on supplies at the Store, explore eerie moors, a desolate
battlefield, and an ancient castle, and solve multi-layered puzzles in search
of treasure.
