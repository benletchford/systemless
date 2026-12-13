---
id: pegleg-demo
kind: game
title: PegLeg Demo
summary: >-
  Classic Macintosh 256-color arcade space shooter by Sean Ansorge and Changeling
  Software. Pilot the Mach Z Battalion Blaster against waves of alien pirates across
  fast-paced full-screen sectors on both PowerPC and 68K.
developer: Sean Ansorge
publisher: Changeling Software
year: 1994
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 2f8563cf6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged PegLeg Demo BinHex archive
      (PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo) on PowerPC at 8-bit color depth.
      Boots to the title screen, starts a new game via New Game, warps to Sector 1,
      responds to mouse movement and firing, destroys an enemy (Score 100, Bonus
      counting down), and completes 635 frontend ticks (635 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7523
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 2f8563cf6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged PegLeg Demo BinHex archive
      (PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo) on 68K at 8-bit color depth.
      Boots to the title screen, enters Sector 1 gameplay via New Game, responds to
      mouse movement and firing, and completes 635 frontend ticks (1,235 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7523
runtime:
  executable_path: PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/peg-leg-demo.hqx
    expected_sha256: cb28538eda39c40f8a8d780212a24de638731a158d521b01724f9a2842cc8b9d
    expected_size: 1220601
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/peg-leg-demo.hqx
    - https://github.com/benletchford/systemless/issues/7523
    license: Demo
    rights_holder: Sean Ansorge / Changeling Software
    permission: >-
      Freely redistributable demonstration version of PegLeg for Macintosh,
      submitted directly to the Info-Mac archives by author Sean Ansorge on
      17 November 1994.
    notes: >-
      Original BinHex archive containing PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo
      (1,220,601 bytes, SHA-256
      cb28538eda39c40f8a8d780212a24de638731a158d521b01724f9a2842cc8b9d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pegleg-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7523
    rights_holder: Sean Ansorge / Changeling Software
    permission: >-
      Fresh Systemless capture from the freely redistributable PegLeg Demo
      Macintosh application.
    notes: >-
      648-by-488 content-only gameplay capture of PegLeg Demo (1994) on PowerPC in
      256 colors showing Sector 1 active combat with the player's ship, alien enemies,
      and HUD (Ships 4, Goomers 4, Sector 1, Score 100, Bonus 456), with no Classic
      Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/peg-leg-demo.hqx
- https://github.com/benletchford/systemless/issues/7523
---

![PegLeg Demo gameplay](incoming/pegleg-demo/gameplay.png)

Play **PegLeg Demo** (1994), the classic Macintosh arcade space shooter by
**Sean Ansorge** and **Changeling Software**. Pilot the Mach Z Battalion Blaster
in 256-color full-screen action as you defend Earth against waves of alien
pirates across escalating sectors.

## Getting Started

- Click **New Game** on the title screen to launch into Sector 1.
- Move the mouse to steer your ship and hold the mouse button to fire.
- Press **Cmd-Shift-D** from the title screen to watch the built-in self-playing
  demo mode.
