---
id: 3d-screamers
kind: game
title: "3D Screamers 1.0b"
summary: >-
  Fast texture-mapped 3D arcade shooter demo for PowerPC and 68K Macintosh by
  Virtually Unlimited, built with the 3D Game Machine library.
developer: Virtually Unlimited
publisher: Virtually Unlimited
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
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 34b95a901
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged three-d-screamers-10b.hqx
      BinHex archive on PowerPC. Verified startup into the 3D Screamers intro
      dialog, clicking GO!, entering the full-screen 3D texture-mapped arena
      (75-79 FPS), firing missiles, registering enemy hits (HITS: 001), and
      taking enemy fire (HEALTH: 096) across 265 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9835
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 34b95a901
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged three-d-screamers-10b.hqx
      BinHex archive on Classic 68K. Verified startup into the intro dialog,
      clicking GO!, entering the 3D arena (25 FPS), and firing missiles
      (MISSILES: 012) across 215 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9835
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/three-d-screamers-10b.hqx
    expected_sha256: 31fcc8de9a393e2f60f1ed6f89a9bd8475525bcbdab886d8aea929fa7b73ff59
    expected_size: 203899
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/three-d-screamers-10b.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9835
    license: Freeware demo
    rights_holder: Virtually Unlimited
    permission: >-
      Freely redistributable demo submitted directly by Virtually Unlimited to
      the public Info-Mac Macintosh games archive.
    notes: >-
      Original BinHex archive three-d-screamers-10b.hqx (203,899 bytes, SHA-256
      31fcc8de9a393e2f60f1ed6f89a9bd8475525bcbdab886d8aea929fa7b73ff59)
      containing the fat-binary 3D-Screamers-v1.0b application for PowerPC and
      68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-screamers/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9835
    license: Freeware demo
    rights_holder: Virtually Unlimited
    permission: >-
      Captured from the unchanged three-d-screamers-10b.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      800-by-600 content-only screenshot of 3D Screamers 1.0b running on
      PowerPC, showing the full-screen 3D texture-mapped arena with an enemy
      craft, terrain, and live HUD (position, angles, FPS, hits, health, and
      missiles).
---

![3D Screamers 1.0b gameplay screenshot showing the 3D texture-mapped arena, enemy craft, and green HUD](incoming/3d-screamers/screenshot.png)

*3D Screamers 1.0b* is a 1995 fat-binary 3D arcade shooter demo for PowerPC and
68K Macintosh created by Virtually Unlimited to showcase its *3D Game Machine*
C library. It features a texture-mapped 3D world with terrain, towers, enemy
craft, explosions, and a live HUD tracking position, orientation, frame rate,
hits, health, and remaining missiles.
