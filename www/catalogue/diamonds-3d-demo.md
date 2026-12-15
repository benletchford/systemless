---
id: diamonds-3d-demo
kind: game
title: Diamonds 3D Demo
summary: >-
  Classic Macintosh 256-color 3D brick-breaker by Varcon Systems and MacSoft
  where you steer a transparent 3D paddle down a deep corridor to clear color
  and diamond bricks.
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
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 88fa649b4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Diamonds 3D Download Demo
      1.0d2 BinHex archive (D3D Download Demo/Diamonds 3D DEMO) on PowerPC at
      640x480 and 8-bit 256-color depth. Boots cleanly to the full-screen bezel
      and bay doors, starts Level 01 (Easy Money) via the NEW button, opens the
      bay doors into the 3D tunnel, launches the red 3D ball, tracks the
      transparent green-framed paddle with mouse movement, and bounces across
      680 frontend ticks (680 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7773
runtime:
  executable_path: D3D Download Demo/Diamonds 3D DEMO
  screen_depth: 8
  screen_size:
  - 640
  - 480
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
    - https://github.com/benletchford/systemless/issues/7773
    license: Demo
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Official downloadable demo (Diamonds 3D Download Demo 1.0d2) submitted to
      Info-Mac by Rodney Jacks for Varcon Systems / MacSoft.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC/68K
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
    - https://github.com/benletchford/systemless/issues/7773
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Fresh Systemless capture from the freely redistributable Diamonds 3D
      Download Demo 1.0d2 Macintosh distribution.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing Level 01 active
      play in the 3D tunnel with diamond bricks, bouncing red sphere,
      transparent paddle, HUD gauges, and no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
- https://github.com/benletchford/systemless/issues/7773
---

Diamonds 3D is a Classic Macintosh 256-color 3D brick-breaker by Varcon Systems
and MacSoft. Guide the transparent 3D paddle with the mouse to launch and
rebound the ball down a perspective corridor, clearing color and diamond bricks
to advance through each level.

![Diamonds 3D Demo gameplay](incoming/diamonds-3d-demo/gameplay.png)
