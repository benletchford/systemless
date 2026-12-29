---
id: rock-solid-23
kind: game
title: "Rock Solid 2.3"
summary: >-
  Classic Macintosh 68K 256-color diamond-mining puzzle and strategy game by
  Richard White. Oversee excavation across 60 subterranean sites on a limited
  budget by building scaffolding, digging tunnels, and deploying drills,
  conveyor belts, and power supplies to extract diamonds.
developer: Richard White
publisher: Richard White
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "Rock Solid v2.3 ƒ/Rock Solid v2.3"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 53f4aef34
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged rock-solid.hqx archive on
      Classic 68K (Rock Solid v2.3 ƒ/Rock Solid v2.3). Boots cleanly through
      the animated stone title screen and Shareware Notice dialog to the menu
      bar, starts Level 1 via File -> New Game, selects the shovel tool ($20),
      digs two dirt tiles (decrementing money from $5000 to $4960), and
      switches back to the scaffolding tool ($10) across 885 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9062
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/rock-solid.hqx
    expected_sha256: 23429480dd4e7c245bfc98242e5fba687a0c16f86c9f33c232a4d3f84979b543
    expected_size: 489028
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/rock-solid.hqx
    - https://github.com/benletchford/systemless/issues/9062
    license: Shareware (Richard White / Info-Mac)
    rights_holder: Richard White
    permission: >-
      Freely redistributable shareware release submitted by the author to the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive rock-solid.hqx (489,028 bytes, SHA-256
      23429480dd4e7c245bfc98242e5fba687a0c16f86c9f33c232a4d3f84979b543),
      containing Rock Solid v2.3 ƒ/Rock Solid v2.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/rock-solid-23/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9062
    license: Shareware (Richard White / Info-Mac)
    rights_holder: Richard White
    permission: >-
      Captured from the unchanged rock-solid.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 800x580 gameplay screenshot of Level 1 after digging into
      the dirt pillar with the shovel tool ($4960 remaining budget).
---

**Rock Solid 2.3** is a 1998 Classic Macintosh 256-color strategy and puzzle
game by Richard White.

As an executive in the Diamond Excavation Corporation's mining division, you
are tasked with extracting diamonds from 60 subterranean sites on a tight
budget. Use scaffolding, shovels, dynamite, conveyor belts, lifts, drills, and
power supplies to reach diamond veins and transport the haul efficiently.

![Rock Solid 2.3 gameplay](incoming/rock-solid-23/screenshot.png)
