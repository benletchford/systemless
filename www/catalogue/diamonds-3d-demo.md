---
id: diamonds-3d-demo
kind: game
title: Diamonds 3D Demo
summary: >-
  Classic Macintosh 3D brick-breaker game by Varcon Systems and MacSoft with
  dual-architecture PowerPC and 68K support, first-person tunnel perspective, and
  mouse-controlled paddle play.
developer: Varcon Systems, Incorporated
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 42139397f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Diamonds 3D Download Demo
      1.0d2 BinHex archive on PowerPC (--prefer-powerpc) and Classic 68K
      (--prefer-classic-68k). Accepts the 256-color monitor prompt, opens the
      metallic 3D cabinet interface, clicks NEW to open the blast doors into
      Level 01 (Easy Money), tracks mouse paddle movement, and animates the 3D
      ball across 580 frontend ticks (580 guest ticks on PPC, 1180 guest ticks
      on 68K) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8056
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
    - https://github.com/benletchford/systemless/issues/8056
    license: Freeware demo
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Freely redistributable playable download demo (Diamonds 3D Download Demo
      1.0d2) distributed via the Info-Mac Archive by Varcon Systems / MacSoft
      (1995).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat-binary
      Diamonds 3D DEMO application (2,432,527 bytes, SHA-256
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
    - https://github.com/benletchford/systemless/issues/8056
    rights_holder: Varcon Systems, Incorporated
    permission: Fresh Systemless capture from the freely redistributable Diamonds 3D Demo distribution.
---

**Diamonds 3D Demo** is a 1995 classic Macintosh 3D brick-breaker game by
Varcon Systems and published by MacSoft, distributed as a fat binary supporting
both PowerPC and 68K.

Click **NEW** to open the blast doors into the 3D tunnel, move the translucent
paddle with the mouse, and bounce the ball to clear all the diamond bricks.

![Diamonds 3D Demo gameplay screenshot](incoming/diamonds-3d-demo/gameplay.png)
