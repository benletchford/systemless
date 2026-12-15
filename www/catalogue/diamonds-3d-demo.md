---
id: diamonds-3d-demo
kind: game
title: Diamonds 3D Demo 1.0d2
summary: >-
  First-person 3D brick-breaking arcade sequel to Diamonds by Rodney Jacks and
  Varcon Systems, published by MacSoft, featuring a wireframe mouse-controlled
  paddle, color-coded bricks, and Power Macintosh acceleration.
developer: Varcon Systems
publisher: MacSoft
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
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: b0e9bc611
    architecture: ppc
    environment: "Native headless ci-test replay of the unchanged Diamonds 3D Download Demo 1.0d2 BinHex archive on PowerPC at 640x480 (8-bit color). Boots into the Diamonds 3D console, clicks NEW to start Level 01 (Easy Money), opens the bay doors into the 3D tunnel, moves the wireframe paddle via mouse input, and bounces the ball in 3D over 486 frontend ticks with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7842
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: b0e9bc611
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Diamonds 3D Download Demo 1.0d2 BinHex archive on Classic 68K at 640x480 (8-bit color). Boots cleanly into the Diamonds 3D console, clicks NEW, and opens Level 01 (Easy Money) over 486 frontend ticks with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7842
runtime:
  executable_path: D3D Download Demo/Diamonds 3D DEMO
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    expected_sha256: 13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0
    expected_size: 2432527
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    - https://github.com/benletchford/systemless/issues/7842
    license: Demo
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Author-submitted Info-Mac freely downloadable demo distribution
      (Diamonds 3D Download Demo 1.0d2) submitted by Rodney Jacks
      (rjacks@austlcm.sps.mot.com) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded fat-binary demo archive containing Diamonds 3D DEMO
      (2,432,527 bytes, SHA-256 13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0).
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
    - https://github.com/benletchford/systemless/issues/7842
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Fresh Systemless capture from the freely redistributable Diamonds 3D
      Download Demo 1.0d2 Macintosh Info-Mac distribution.
    notes: >-
      434-by-330 content-only PowerPC gameplay capture showing Level 01 (Easy Money)
      inside the 3D tunnel with diamond bricks, the green wireframe paddle, and the
      red ball in play, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
- https://github.com/benletchford/systemless/issues/7842
---

Diamonds 3D Demo 1.0d2 is the freely distributed Macintosh demo of Varcon
Systems' first-person 3D brick-breaking sequel to *Diamonds*, published by
MacSoft. Players steer a wireframe paddle in a 3D tunnel to bounce a ball into
diamond and color-coded bricks across PowerPC and 68K Macintosh hardware.

![Diamonds 3D Demo gameplay](incoming/diamonds-3d-demo/gameplay.png)
