---
id: mutant-dungeon-vr-10
kind: game
title: "MutantDungeonVR 1.0"
summary: >-
  Classic PowerPC Macintosh first-person 3D dungeon shooter by Viktor Lidholt
  featuring texture-mapped corridors, mutant enemies, and keyboard movement and
  combat.
developer: Viktor Lidholt
publisher: Viktor Lidholt
year: 1996
architectures:
- ppc
default_architecture: ppc
category: FPS
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 1b7251bed
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mutant-dungeon-vr-10-ppc.hqx
      archive on PowerPC at 640x480 8-bit color. Boots cleanly to the shareware
      notice, dismisses it via Let me try it first! to the title menu, starts
      gameplay via P - Play Game, renders the 3D texture-mapped dungeon corridor
      with HUD and mutant enemy, moves forward with the Up arrow key, and fires
      the weapon with Control across 575 frontend ticks (575 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9173
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mutant-dungeon-vr-10-ppc.hqx
    expected_sha256: 7d73c09bcbc4a7d2a5a3a3b828feb7865e27950b6a491c986f58f1f7323abb97
    expected_size: 1572362
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mutant-dungeon-vr-10-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9173
    license: Shareware (Info-Mac)
    rights_holder: Viktor Lidholt
    permission: >-
      Author-submitted $10 shareware release to the Info-Mac Archive by Viktor
      Lidholt (d95vil@csd.uu.se), freely redistributable as the intact
      unregistered shareware package.
    notes: >-
      Original BinHex-encoded archive mutant-dungeon-vr-10-ppc.hqx (1,572,362
      bytes, SHA-256 7d73c09bcbc4a7d2a5a3a3b828feb7865e27950b6a491c986f58f1f7323abb97)
      containing the PowerPC Macintosh application MutantDungeonVR(PPC)1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mutant-dungeon-vr-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9173
    license: Shareware (Info-Mac)
    rights_holder: Viktor Lidholt
    permission: >-
      Captured from the unchanged mutant-dungeon-vr-10-ppc.hqx archive running
      in Systemless on PowerPC.
    notes: >-
      Content-only 640x480 screenshot of MutantDungeonVR 1.0 running on PowerPC
      showing a texture-mapped 3D dungeon corridor, green mutant enemy,
      first-person weapon, and status HUD.
---

**MutantDungeonVR 1.0** is a classic PowerPC Macintosh first-person 3D dungeon
shooter created by **Viktor Lidholt** in 1996.

Dismiss the shareware notice and select **P - Play Game** to enter the dungeon.
Use the **arrow keys** to move and turn through the corridors and press
**Control** to fire at approaching mutants.

![MutantDungeonVR 1.0](incoming/mutant-dungeon-vr-10/screenshot.png)
