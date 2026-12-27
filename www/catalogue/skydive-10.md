---
id: skydive-10
kind: game
title: SkyDive 1.0
summary: >-
  Classic 68K Macintosh shareware freefall arcade shooter by Joe Flores (PURGE)
  where you battle rival skydivers mid-air before hitting the ground.
developer: Joe Flores
publisher: PURGE
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /sky-dive-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: d6089c9c2
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged SkyDive 1.0 BinHex archive (SkyDive Folder/SkyDive 1.0) on 68K at 8-bit color depth (screen_depth: 8). Boots cleanly to the Skydive v1.0 title screen, starts active freefall gameplay from the File menu with enemy skydivers, projectiles, health and ammo meters, descending altitude bar, sound effects, and explosions across 475 frontend ticks (1,013 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7970
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 8d84d4f3d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sky-dive-10.hqx archive
      on classic 68K. Boots cleanly to the title screen, starts active gameplay
      via File -> New Game, steers the skydiver horizontally with mouse
      movement, fires projectiles on mouse click with ammo and sound updates,
      and spawns enemy skydivers and fighter jets across 160 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8919
runtime:
  executable_path: SkyDive Folder/SkyDive 1.0
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6
    size_bytes: 199435
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
    - https://github.com/benletchford/systemless/issues/7970
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
    - https://github.com/benletchford/systemless/issues/8919
    license: Shareware
    rights_holder: Joe Flores / PURGE
    permission: 'Author-submitted Info-Mac shareware archive (From: jflores@mines.edu (Joe)).
      The bundled Réåd Mê document states: "If you do use the game on a regular basis (i.e. more
      than an irregular basis) pay us the Shareware fee...".'
    notes: Original BinHex-encoded Macintosh shareware archive containing SkyDive Folder/SkyDive
      1.0, Levels, and Réåd Mê (199,435 bytes, SHA-256 40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e44868a0369012c8616473556ddc1495d03b7ace8fefd4d034e09e3b21e0845b
    size_bytes: 1898
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7970
    rights_holder: Joe Flores / PURGE
    permission: >-
      Fresh Systemless capture from the freely redistributable SkyDive 1.0 Macintosh
      shareware distribution.
    notes: >-
      450-by-330 content-only 68K 8-bit gameplay capture showing rival skydivers in
      freefall, active projectiles, health and ammo meters, and the altitude bar,
      excluding the Classic Mac window title bar, menu bar, and desktop framing.
- id: capture-sky-dive-10
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/skydive-10/sky-dive-10.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8919
    license: Freeware (submitted to Info-Mac)
    rights_holder: Joe Flores
    permission: Captured from the unchanged sky-dive-10.hqx archive running in Systemless.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
- https://github.com/benletchford/systemless/issues/7970
---

SkyDive 1.0 is a Classic 68K Macintosh shareware freefall arcade shooter by Joe
Flores (PURGE). Blast rival skydivers in mid-air while watching your health,
ammunition, and remaining altitude.

![SkyDive 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/e4/e44868a0369012c8616473556ddc1495d03b7ace8fefd4d034e09e3b21e0845b.png)

Choose **New Game** from the **File** menu to jump, and click the mouse to
shoot.
