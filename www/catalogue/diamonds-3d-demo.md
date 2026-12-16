---
id: diamonds-3d-demo
kind: game
title: Diamonds 3D Demo 1.0d2
summary: >-
  Classic 1995 PowerPC Macintosh 3D brick-breaking arcade demo by Varcon Systems
  and MacSoft featuring a first-person tunnel perspective, translucent mouse-controlled
  paddle, and diamond-clearing puzzle levels.
developer: Varcon Systems, Incorporated
publisher: MacSoft
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 5624aa224
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged diamonds-three-d-demo.hqx archive
      (D3D Download Demo/Diamonds 3D DEMO) on PowerPC at 8-bit color depth. Boots cleanly
      to the main 3D console, clicks NEW to open the blast doors to Level 01 (Easy Money),
      positions the translucent paddle over the red ball, and clicks to launch the ball
      into the tunnel, smashing diamond bricks and scoring 1000 points across 585 frontend
      ticks (585 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7961
runtime:
  executable_path: D3D Download Demo/Diamonds 3D DEMO
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    expected_sha256: 13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0
    expected_size: 2432527
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    - https://github.com/benletchford/systemless/issues/7961
    license: Freeware Demo
    rights_holder: Varcon Systems, Incorporated / MacSoft
    permission: >-
      Official public download demo ("Diamonds 3D Download Demo 1.0d2") published by
      MacSoft from the Varcon games collection and distributed via the Info-Mac archive.
    notes: >-
      Original BinHex archive containing D3D Download Demo/Diamonds 3D DEMO (2,432,527
      bytes, SHA-256 13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/diamonds-3d-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7961
    rights_holder: Varcon Systems, Incorporated / MacSoft
    permission: >-
      Fresh Systemless capture from the freely redistributable Diamonds 3D Download Demo
      1.0d2 Macintosh distribution.
    notes: >-
      620-by-457 content-only PowerPC 8-bit gameplay capture showing Level 01 (Easy Money)
      with the red ball in play inside the 3D tunnel, the translucent paddle, diamond
      bricks, and a 1000-point score popup, excluding the Classic Mac menu bar and
      desktop framing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
- https://github.com/benletchford/systemless/issues/7961
---

Diamonds 3D Demo 1.0d2 is the 1995 Classic Macintosh 3D brick-breaking arcade demo
developed by Varcon Systems and published by MacSoft. Guide a translucent paddle
with the mouse to bounce the ball down a 3D corridor and clear all the diamond
bricks on each level.

![Diamonds 3D Demo 1.0d2 gameplay](incoming/diamonds-3d-demo/gameplay.png)

Click **NEW** (or press **Command-N**) to open the blast doors to Level 01, then
move the paddle over the ball and click to launch it into play.
