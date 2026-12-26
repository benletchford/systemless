---
id: 3d-screamers-10b
kind: game
title: "3D Screamers 1.0b"
summary: >-
  Fast-paced first-person 3D arcade shooter demo by Virtually Unlimited built
  with the 3D Game Machine engine, featuring texture-mapped terrain, enemy
  ships, missiles, and a live telemetry HUD.
developer: Virtually Unlimited
publisher: Virtually Unlimited
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 7753460c1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged three-d-screamers-10b.hqx
      archive on PowerPC at 800x600. Boots cleanly to the 3D Screamers v1.0b
      intro dialog, enters the 3D arena after clicking GO!, renders the
      texture-mapped 3D world, enemy screamers, and live green HUD (POS,
      ANGLES, FPS, HITS, HEALTH, MISSILES) at 77-98 FPS, and responds to
      keyboard movement and steering across 295 frontend ticks (295 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9239
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 7753460c1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged three-d-screamers-10b.hqx
      archive on Classic 68K at 800x600. Boots cleanly through the intro dialog
      and GO! into 3D gameplay at 33 FPS with responsive keyboard steering and
      live HUD updates across 295 frontend ticks (890 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9239
artifacts:
- id: archive
  role: archive
  format: hqx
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
    - https://github.com/benletchford/systemless/issues/9239
    license: Freeware Demo (Virtually Unlimited / Info-Mac)
    rights_holder: Virtually Unlimited
    permission: >-
      Author-submitted classic Macintosh 3D arcade demo (From:
      main@virtually.mcnet.ch, Virtually Unlimited) distributed via the Info-Mac
      Archive with free redistribution permitted.
    notes: >-
      Original BinHex-encoded archive three-d-screamers-10b.hqx (203,899 bytes,
      SHA-256 31fcc8de9a393e2f60f1ed6f89a9bd8475525bcbdab886d8aea929fa7b73ff59)
      containing the fat PowerPC/68K Macintosh application 3D-Screamers-v1.0b.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-screamers-10b/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9239
    license: Freeware Demo (Virtually Unlimited / Info-Mac)
    rights_holder: Virtually Unlimited
    permission: >-
      Captured from the unchanged three-d-screamers-10b.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x600 gameplay screenshot of 3D Screamers 1.0b showing
      the texture-mapped 3D arena, enemy screamers, and live HUD.
---
