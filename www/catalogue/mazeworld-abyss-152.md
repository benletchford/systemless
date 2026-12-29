---
id: mazeworld-abyss-152
kind: game
title: Mazeworld Abyss 1.5.2
summary: >-
  First-person textured 3D maze shooter for PowerPC Macintosh by Michael R.
  Howard (Farfetch Software). Navigate psychedelic labyrinths, dodge enemy
  projectiles, and battle monsters across multi-level corridors.
developer: Farfetch Software
publisher: Farfetch Software
year: 1997
architectures:
- ppc
default_architecture: ppc
category: FPS
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: ef2b67e23
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mazeworld Abyss 1.5.2 PPC
      BinHex archive (Mazeworld Abyss 1.5.2 PPC/Mazeworld Abyss 1.5.2) on PowerPC
      in 8-bit color. Dismisses the shareware reminder, starts a new game via
      File -> New Game, renders the textured 3D first-person maze, enemy eyeball
      monsters, energy projectiles, and HUD, and responds to keypad movement and
      turning controls (Keypad 8 forward, Keypad 9 turn) across 520 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8688
runtime:
  executable_path: Mazeworld Abyss 1.5.2 PPC/Mazeworld Abyss 1.5.2
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mazeworld-abyss-152-ppc.hqx
    expected_sha256: 34bdb00aa690eaf543434424c26943e7fd3b01c03b5c329d7da363e65c55da21
    expected_size: 1314286
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mazeworld-abyss-152-ppc.hqx
    - https://github.com/benletchford/systemless/issues/8688
    license: Shareware
    rights_holder: Farfetch Software
    permission: >-
      Freely redistributable shareware release ($10 registration) distributed
      through the Info-Mac archives by Farfetch Software (Michael R. Howard).
    notes: >-
      Original BinHex archive containing Mazeworld Abyss 1.5.2 PPC/Mazeworld
      Abyss 1.5.2 (1,314,286 bytes, SHA-256
      34bdb00aa690eaf543434424c26943e7fd3b01c03b5c329d7da363e65c55da21).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mazeworld-abyss-152/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8688
    rights_holder: Farfetch Software
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Mazeworld Abyss 1.5.2 PowerPC Macintosh application.
    notes: >-
      Content-only gameplay capture of Mazeworld Abyss 1.5.2 on PowerPC in 8-bit
      color showing a textured 3D first-person corridor, an enemy firing an
      energy orb, and the bottom Shield/Score/Level HUD, with no Classic Mac
      menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mazeworld-abyss-152-ppc.hqx
- https://github.com/benletchford/systemless/issues/8688
---

![Mazeworld Abyss 1.5.2 gameplay](incoming/mazeworld-abyss-152/screenshot.png)

Explore **Mazeworld Abyss 1.5.2** (1997), **Michael R. Howard**'s (**Farfetch
Software**) PowerPC first-person 3D maze shooter in the *Mazeworld* series.
Navigate vibrant, textured 3D corridors, dodge incoming energy orbs, and battle
monsters across multi-level labyrinths.

## Getting Started

- Press **Return** (or click **OK**) to dismiss the shareware reminder dialog.
- Press **Command-N** (or press **Esc** to toggle Desktop Mode and choose
  **File -> New Game**) to start a new game.
- Use the numeric keypad (**8** to move forward, **7/9** or **4/6** to turn) to
  navigate the 3D maze.
