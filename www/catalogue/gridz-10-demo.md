---
id: gridz-10-demo
kind: game
title: Gridz 1.0 Demo
summary: >-
  Fast-paced 3D action-strategy game by Green Dragon Creations where you pilot
  ToolBots across neon grids to claim territory and outmaneuver rival bots.
developer: Green Dragon Creations, Inc.
publisher: Green Dragon Creations, Inc.
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 5cb682662
    architecture: ppc
    environment: "Native headless ci-test replay of the unchanged Gridz 1.0 Demo BinHex archive on PowerPC at 800x600 in 256-color mode (screen_depth: 8). Launches cleanly to the 3D main menu; clicking New Game opens player setup, clicking OK starts Level 1 on the neon grid, and holding Up and Right arrow keys moves the ToolBot across the grid while updating the minimap and counters across 720 frontend ticks (854 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7938
runtime:
  executable_path: Gridz 1.0 Demo Installer/Gridz Demo ƒ/Gridz™ Demo
  screen_depth: 8
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 9c5053696db598fdd5c8c592bc31e9dd2ce6cf7f8895d15e9c74d40d245722a2
    size_bytes: 4895045
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/gridz-10-demo.hqx
    - https://github.com/benletchford/systemless/issues/7938
    license: Demo
    rights_holder: Green Dragon Creations, Inc.
    permission: Freely redistributable Info-Mac publisher demo of Gridz 1.0.
    notes: >-
      Original BinHex-encoded fat (PowerPC and Classic 68K) Macintosh demo of Gridz
      1.0 by Green Dragon Creations, Inc. containing 3 of 30 levels and 3 of 15 ToolBots
      (4,895,045 bytes, SHA-256
      9c5053696db598fdd5c8c592bc31e9dd2ce6cf7f8895d15e9c74d40d245722a2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ef12cd75ffbb439523372ae29a04c9643ad7d49a4bf3deee6769f54449d54da9
    size_bytes: 45526
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7938
    rights_holder: Green Dragon Creations, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Gridz 1.0 Demo
      Macintosh Info-Mac distribution.
    notes: >-
      800-by-580 content-only PowerPC gameplay capture showing Level 1 on the 3D neon
      grid with the player ToolBot, HUD, and minimap, excluding the Classic Mac menu
      bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/gridz-10-demo.hqx
- https://github.com/benletchford/systemless/issues/7938
---

Gridz 1.0 Demo is a 1997 action-strategy game by Green Dragon Creations, Inc.
This Info-Mac demo includes 3 of the 30 levels and 3 of the 15 ToolBots from
the full game. Click **New Game**, choose your color and name, click **OK**,
and use the arrow keys to navigate the 3D neon grid.
