---
id: diamonds-3d-demo
kind: game
title: "Diamonds 3D Demo"
summary: >-
  Classic Macintosh 3D brick-breaking arcade game by Varcon Systems and MacSoft
  where you guide a bouncing ball down a perspective tunnel to clear color and
  diamond bricks.
developer: Varcon Systems
publisher: MacSoft
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  executable_path: "D3D Download Demo/Diamonds 3D DEMO"
  screen_size:
  - 800
  - 600
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 337ac6e8a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged diamonds-three-d-demo.hqx
      archive on PowerPC at 800x600 8-bit color. Boots cleanly to the Diamonds
      3D console interface, starts Level 01 (Easy Money) via the NEW button,
      launches the red 3D ball into the tunnel on click, and responds to mouse
      paddle movement across 582 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9633
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    expected_sha256: 13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0
    expected_size: 2432527
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/diamonds-three-d-demo.hqx
    - https://github.com/benletchford/systemless/issues/9633
    license: Freeware Demo (Info-Mac)
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Promotional Download Demo 1.0d2 distributed via the Info-Mac Archive,
      freely redistributable as the intact demonstration package.
    notes: >-
      Original BinHex-encoded archive diamonds-three-d-demo.hqx (2,432,527
      bytes, SHA-256
      13ffbbf59cd4dbedd5f1d02e29f6753b2bf5fb130f96682a227d02eb951974f0)
      containing Diamonds 3D Download Demo 1.0d2 (PowerPC/68K fat Macintosh
      application) published by MacSoft from the Varcon games collection.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/diamonds-3d-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9633
    license: Freeware Demo (Info-Mac)
    rights_holder: Varcon Systems, Incorporated
    permission: >-
      Captured from the unchanged diamonds-three-d-demo.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x600 screenshot of Diamonds 3D Demo running on PowerPC
      showing Level 01 (Easy Money) with the 3D tunnel, red ball in flight,
      green laser paddle, and diamond bricks.
---

![Diamonds 3D Demo gameplay screenshot showing Level 01 Easy Money with the 3D tunnel, bouncing red ball, paddle, and diamond bricks](incoming/diamonds-3d-demo/screenshot.png)

*Diamonds 3D Demo* is a classic Macintosh 3D brick-breaking arcade game
developed by **Varcon Systems** and published by **MacSoft** in 1995.

Click **NEW** (or press **Command-N**) to start a game, move the paddle with
the mouse, and click to launch the ball down the 3D tunnel. Clear all of the
diamond bricks to complete each level, matching your ball color to color bricks
using the Color Energizer bricks on later stages.
