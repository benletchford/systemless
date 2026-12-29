---
id: macstones-12
kind: game
title: MacStones 1.2
summary: >-
  1999 classic Macintosh freeware puzzle game by Craig Landrum porting Same
  Gnome (SameGame) with animated rotating marbles and custom scenario support.
developer: Craig Landrum
publisher: Blueridge Technologies, Inc.
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: f75c5a5fc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged macstones-12.hqx archive
      on classic 68K (MacStones Folder/MacStones). Verifies booting to the
      15x10 marble board (52 / 47 / 51, Score: 0), clicking adjacent matching
      marble groups to clear them with gravity drop (52 / 44 [2] / 48,
      Score: 2), with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8553
runtime:
  executable_path: MacStones Folder/MacStones
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/macstones-12.hqx
    expected_sha256: 7395cc5d486a9b811137b4034a178a06cadbf30d9fc7a45437ecc69423f063f5
    expected_size: 546880
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/macstones-12.hqx
    - https://github.com/benletchford/systemless/issues/8553
    license: Freeware (freely redistributable)
    rights_holder: Craig Landrum / Blueridge Technologies, Inc.
    permission: >-
      Submitted directly by the author Craig Landrum (craigl@blueridge.com) to
      the Info-Mac archive as freeware.
    notes: >-
      Original BinHex archive macstones-12.hqx (546,880 bytes, SHA-256
      7395cc5d486a9b811137b4034a178a06cadbf30d9fc7a45437ecc69423f063f5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macstones-12/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8553
    license: Freeware (freely redistributable)
    rights_holder: Craig Landrum / Blueridge Technologies, Inc.
    permission: >-
      Captured from the unchanged macstones-12.hqx archive running in
      Systemless.
---

![MacStones 1.2 gameplay](incoming/macstones-12/gameplay.png)

**MacStones 1.2** is a 1999 classic Macintosh freeware puzzle game by Craig
Landrum (Blueridge Technologies, Inc.) porting the Linux **Same Gnome**
(SameGame) puzzle. Click groups of two or more adjacent matching marbles to
clear them from the 15x10 board—larger groups award exponentially higher
scores, and clearing the entire board earns a bonus.
