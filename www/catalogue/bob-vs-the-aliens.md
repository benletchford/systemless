---
id: bob-vs-the-aliens
kind: game
title: Bob vs The Aliens
summary: >-
  Classic 1997 68K Macintosh side-scrolling action platformer by Laurie Murphy
  (Foxchange Productions) where secret agent Bob battles surviving aliens in an
  underground base with his energy gun.
developer: Laurie Murphy (Foxchange Productions)
publisher: Foxchange Productions
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /bob-vs-the-aliens-121
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 6a410827f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bob vs The Aliens 1.2.1 BinHex
      archive (Bob 1.2.1/Bob vs The Aliens) on Classic 68K at 800x600 in 8-bit color.
      Boots cleanly to the title screen, dismisses the shareware dialog via Not Yet,
      starts Level 1 from the main menu, scrolls smoothly on Right Arrow input while
      collecting an orb (= 5 to = 6), and fires energy shots with sound on Space across
      1,010 frontend ticks (1,590 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7558
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 0db6e3c5a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bob-121.hqx archive on
      68K (Bob 1.2.1/Bob vs The Aliens). Boots cleanly to the Foxchange
      Productions title dialog, advances past the shareware reminder (Not Yet)
      to the main menu, enters side-scrolling gameplay on clicking Play, and
      responds to keyboard movement (Right arrow) and energy gun firing (Space)
      with level scrolling, enemies, UFOs, and lives HUD across 1,125 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8970
runtime:
  executable_path: Bob 1.2.1/Bob vs The Aliens
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de
    size_bytes: 714052
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
    - https://github.com/benletchford/systemless/issues/7558
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
    - https://github.com/benletchford/systemless/issues/8970
    license: Shareware
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: Freely redistributable shareware release of Bob vs The Aliens 1.2.1 submitted
      directly by author Laurie Murphy to the Info-Mac archives.
    notes: Original BinHex 68K archive containing Bob 1.2.1/Bob vs The Aliens (714,052 bytes,
      SHA-256 fcc2fc0bb83ee06c11234e16910cc0c4cc7f28df9ab4348f9ff9d741961456de).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 01603fc1429440f7c1845e88ee971fb947d08e7293cd71706b28d004215b5334
    size_bytes: 2783
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7558
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: >-
      Fresh Systemless capture from the freely redistributable Bob vs The Aliens
      1.2.1 Macintosh application.
    notes: >-
      641-by-482 content-only gameplay capture of Bob vs The Aliens 1.2.1 Level 1 on
      Classic 68K showing Bob, two energy shots mid-flight, an alien enemy on the right
      platform, red portals, and the orb counter with no menu bar, window frame, or
      host UI.
- id: capture-bob-vs-the-aliens-121
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bob-vs-the-aliens/bob-vs-the-aliens-121.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8970
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: Laurie Murphy (Foxchange Productions)
    permission: Captured from the unchanged bob-121.hqx archive running in Systemless.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bob-121.hqx
- https://github.com/benletchford/systemless/issues/7558
---

![Bob vs The Aliens gameplay](https://assets.systemless.org/catalogue/media/sha256/01/01603fc1429440f7c1845e88ee971fb947d08e7293cd71706b28d004215b5334.png)

Play **Bob vs The Aliens** (1997), the classic 68K Macintosh side-scrolling action
platformer by **Laurie Murphy** (**Foxchange Productions**). Take control of secret
agent Bob as he infiltrates an underground alien base armed with an energy gun and
battles surviving alien forces.

## Getting Started

- Click **Continue** on the title screen, wait a few seconds for **Not Yet** to
  enable on the shareware dialog, and click **Play** on the main menu.
- Use the **Arrow keys** to move and jump across the red platforms.
- Press **Space** to fire Bob's energy gun at alien enemies.
