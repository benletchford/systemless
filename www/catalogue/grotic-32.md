---
id: grotic-32
kind: game
title: GROTIC 3.2
summary: >-
  Classic Macintosh PowerPC 256-color arcade-puzzle bubble-shooter by René
  Bauer (Imp89) where you aim with the mouse to clear matching colored spheres
  before the ceiling closes in.
developer: René Bauer
publisher: Imp89
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 88fa649b4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged GROTIC 3.2 PPC BinHex
      archive (GROTIC 3.2 PPC/GROTIC 3.2 PPC) on PowerPC at 640x480 and 8-bit
      256-color depth. Boots cleanly to the title/menu screen, starts Level 01
      via the play button, clears the ready banner into active play, aims the
      bottom launcher toward the mouse cursor, descends the ceiling, and counts
      down the level timer (169 to 158) across 610 frontend ticks (610 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7771
runtime:
  executable_path: GROTIC 3.2 PPC/GROTIC 3.2 PPC
  screen_size:
  - 640
  - 480
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/grotic-32-ppc.hqx
    expected_sha256: 28fe8ed2c12473f143f981f75a0d729ce6254c4ac4b42faf1dfdf6dc602992de
    expected_size: 1079523
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/grotic-32-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7771
    license: Shareware
    rights_holder: René Bauer
    permission: >-
      Author-submitted Info-Mac shareware distribution by René Bauer
      (rebauer@studi.unizh.ch, Imp89). Unregistered shareware edition includes
      7 playable levels.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC GROTIC 3.2
      application (1,079,523 bytes, SHA-256
      28fe8ed2c12473f143f981f75a0d729ce6254c4ac4b42faf1dfdf6dc602992de).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/grotic-32/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7771
    rights_holder: René Bauer
    permission: >-
      Fresh Systemless capture from the freely redistributable GROTIC 3.2
      Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing Level 01 active
      play with colored spheres, descending ceiling, aimed launcher, level
      timer, and no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/grotic-32-ppc.hqx
- https://github.com/benletchford/systemless/issues/7771
---

GROTIC 3.2 is a Classic Macintosh PowerPC 256-color arcade-puzzle game by René
Bauer (Imp89). Aim the launcher with the mouse to fire colored spheres into the
playfield and match groups of three or more before time runs out. The
unregistered shareware edition includes 7 playable levels.
