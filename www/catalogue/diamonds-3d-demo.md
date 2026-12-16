---
id: diamonds-3d-demo
kind: game
title: Diamonds 3D Demo
summary: >-
  Classic Macintosh 3D brick-breaking arcade game demo by Varcon Systems and
  MacSoft, bringing the Diamonds series into a first-person 3D tunnel.
developer: Varcon Systems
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 9e3dc36bd
    architecture: ppc
    environment: "Native headless ci-test replay of the unchanged Diamonds 3D Download Demo 1.0d2 BinHex archive (D3D Download Demo/Diamonds 3D DEMO) on PowerPC at 8-bit color depth (screen_depth: 8). Boots cleanly to the 3D arcade cabinet interface, starts Level 01 (Easy Money) via NEW, launches the ball on click, tracks mouse movement with the 3D paddle, and breaks diamond bricks (+1000) across 430 frontend ticks (430 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7980
runtime:
  executable_path: D3D Download Demo/Diamonds 3D DEMO
  screen_depth: 8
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
    - https://github.com/benletchford/systemless/issues/7980
    license: Freeware
    rights_holder: Varcon Systems
    permission: "Freely redistributable Info-Mac download demonstration archive (Diamonds 3D Download Demo 1.0d2)."
    notes: >-
      Original BinHex-encoded Macintosh demonstration archive containing D3D
      Download Demo/Diamonds 3D DEMO (2,432,527 bytes, SHA-256
      13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0).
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
    - https://github.com/benletchford/systemless/issues/7980
    rights_holder: Varcon Systems
    permission: >-
      Fresh Systemless capture from the freely redistributable Diamonds 3D
      Download Demo 1.0d2 distribution.
    notes: >-
      640-by-480 content-only PowerPC 8-bit gameplay capture from Level 01
      (Easy Money) showing the 3D tunnel, metallic cabinet bezel, bouncing red
      ball, green 3D paddle, and +1000 diamond break score, excluding emulator
      letterboxing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
- https://github.com/benletchford/systemless/issues/7980
---

Diamonds 3D is a 1995 classic Macintosh 3D brick-breaking arcade game developed
by Varcon Systems and published by MacSoft, reimagining the classic Diamonds
formula inside a first-person 3D perspective tunnel.

![Diamonds 3D Demo gameplay](incoming/diamonds-3d-demo/gameplay.png)

Click NEW to open the bay doors, launch the ball, and move the mouse to steer
your translucent 3D paddle and smash color-matched diamond blocks.
