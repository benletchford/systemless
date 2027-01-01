---
id: chaosvr-06a
kind: game
title: "ChaosVR 0.6a"
summary: >-
  1995 Macintosh PowerPC first-person 3D flight and exploration alpha demo by
  Virtually Unlimited, SNC, built on their 3D Game Machine (3DGM) engine with
  a cockpit viewport, textured 3D terrain and towers, and live HUD telemetry.
developer: Virtually Unlimited, SNC
publisher: Virtually Unlimited, SNC
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 93cb1234f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged chaos-vr-06a.hqx BinHex
      archive on PowerPC. Verified startup info dialog ("ChaosVR - alpha demo
      v0.6", Virtually Unlimited, SNC), clicking "GO!", 3D Game Machine
      world-map loading (WORLDMAP: 1007), cockpit viewport rendering with
      textured 3D terrain and towers, HUD telemetry (POS, ANGLES, SPEED), and
      live flight-control input (Up arrow pitching to -103, Right arrow
      turning to -034) across 320 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9807
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chaos-vr-06a.hqx
    expected_sha256: 74879ee7b5362afc513198a66cf02bda69d9ffc462a8e7276fa99f227ecdfab9
    expected_size: 381986
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chaos-vr-06a.hqx
    - https://github.com/benletchford/systemless/issues/9807
    license: Freeware Demo
    rights_holder: Virtually Unlimited, SNC
    permission: >-
      Freely redistributable pre-release alpha demo ("ChaosVR - alpha demo
      v0.6", Copyright 1995 by Virtually Unlimited, SNC) distributed via the
      Info-Mac archive to showcase the 3D Game Machine (3DGM) engine.
    notes: >-
      Original BinHex-encoded StuffIt archive chaos-vr-06a.hqx (381,986 bytes,
      SHA-256 74879ee7b5362afc513198a66cf02bda69d9ffc462a8e7276fa99f227ecdfab9)
      containing ChaosVR alpha demo v0.6.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chaosvr-06a/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9807
    license: Freeware Demo
    rights_holder: Virtually Unlimited, SNC
    permission: >-
      Captured from the unchanged chaos-vr-06a.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      800-by-600 content-only screenshot of ChaosVR 0.6a running on PowerPC,
      showing the cockpit viewport, textured 3D terrain and towers, and live
      POS/ANGLES/SPEED HUD telemetry.
---

![ChaosVR 0.6a gameplay screenshot showing the cockpit viewport, textured 3D terrain and towers, and HUD telemetry](incoming/chaosvr-06a/screenshot.png)

*ChaosVR 0.6a* is a 1995 Macintosh PowerPC first-person 3D flight and
exploration alpha demo by Virtually Unlimited, SNC, built on their proprietary
*3D Game Machine* (3DGM) engine. Players pilot a craft from a full-screen
cockpit with live position, attitude, and speed telemetry across a textured 3D
landscape.
