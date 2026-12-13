---
id: shadow-wraith-demo
kind: game
title: Shadow Wraith Demo
summary: >-
  Classic Macintosh cyberpunk top-down arcade shooter by Terminal Sunset Software
  and StarPlay Productions where you pilot a digital bioclone ship through
  circuit-board mazes, battling enemies and collecting weapons across two demo levels.
developer: Terminal Sunset Software
publisher: StarPlay Productions
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 83cdfe9ad
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Shadow Wraith Demo
      BinHex/Compact Pro archive (ShadowWraith_Demo.cpt/ShadowWraith/ShadowWraith Demo) on PowerPC.
      Dismisses the 256-color mode and Quit Other Applications dialogs, renders the
      StarPlay Productions splash, story intro, and animated main menu, clicks New Game,
      enters Level 1, and responds to flight controls (flying the ship off the
      launchpad into the circuit-board arena) across 840 frontend ticks (840 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7498
runtime:
  screen_size: [640, 480]
  screen_depth: 8
  executable_path: ShadowWraith_Demo.cpt/ShadowWraith/ShadowWraith Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 84eaf7a0545b6b55c80674345f2f7e342dbd1eec8bbbce3e064f56f5fd08eb81
    size_bytes: 3314624
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/shadow-wraith-demo.hqx
    - https://github.com/benletchford/systemless/issues/7498
    license: Demo
    rights_holder: StarPlay Productions / Terminal Sunset Software
    permission: >-
      Freely redistributable playable demo (2 levels, saving disabled) in the
      original Info-Mac distribution (shadow-wraith-demo.hqx).
    notes: >-
      Original BinHex-encoded Compact Pro archive containing the fat (PowerPC and
      68K) Shadow Wraith Demo application (3,314,624 bytes, SHA-256
      84eaf7a0545b6b55c80674345f2f7e342dbd1eec8bbbce3e064f56f5fd08eb81).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: bb94d0f8d4a67b943a3879cbefc8c1634776ea885adfbdecec4e421d9bb2f58f
    size_bytes: 116358
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7498
    rights_holder: StarPlay Productions / Terminal Sunset Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Shadow Wraith Demo
      Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Shadow Wraith Demo in Level 1
      showing the player ship launched into the circuit-board arena, shield and hull
      integrity bars, scanner minimap, and weapons HUD with no Classic Mac menu bar, window
      title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/shadow-wraith-demo.hqx
- https://github.com/benletchford/systemless/issues/7498
---

![Shadow Wraith Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/bb/bb94d0f8d4a67b943a3879cbefc8c1634776ea885adfbdecec4e421d9bb2f58f.png)

Play **Shadow Wraith Demo** (1995), **Terminal Sunset Software** and **StarPlay
Productions'** classic Macintosh cyberpunk top-down arcade shooter. Navigate
your bioclone ship through circuit-board mazes, battle hostile security drones,
collect keys and weapon upgrades, and fight through two playable demo levels.

## Controls

- **Numpad / Keyboard** — Pilot and rotate your ship (configurable in Preferences)
- **Choose `No` in Quit Other Applications, click past the story, then choose `NEW GAME`** — Enter Level 1
