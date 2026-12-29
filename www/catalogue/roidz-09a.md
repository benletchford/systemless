---
id: roidz-09a
kind: game
title: Roidz 0.9a
summary: >-
  2000 Classic Macintosh Asteroids-style vector space arcade game by
  DeathPigeon featuring real-time physics sliders for game speed, space
  friction, and coefficient of restitution, plus a persistent high-score table.
developer: DeathPigeon
publisher: DeathPigeon
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: Roidz0.9a/Roidz0.9a
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: b6158e712
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged roidz-09a.hqx archive on
      68K (Roidz0.9a/Roidz0.9a). Boots cleanly to the High Scores screen, enters
      full-screen 800x600 space gameplay on clicking Start, renders the HUD
      (Shields, Ships, Score, Game Speed, Space Friction, C.O.R., RESET, QUIT),
      ship, and vector asteroids, and responds to keyboard movement and firing
      with asteroid collisions across 370 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8968
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/roidz-09a.hqx
    expected_sha256: 8e79c1a0639f52b51b1dfcc0fa4efb0b86b8935bfb1b05a0b5af8847d29a6f15
    expected_size: 1025907
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/roidz-09a.hqx
    - https://github.com/benletchford/systemless/issues/8968
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: DeathPigeon
    permission: >-
      Author-submitted freeware release uploaded directly to the Info-Mac
      archive by DeathPigeon (dethpigeon@hotmail.com).
    notes: >-
      Original BinHex-encoded archive roidz-09a.hqx (1,025,907 bytes, SHA-256
      8e79c1a0639f52b51b1dfcc0fa4efb0b86b8935bfb1b05a0b5af8847d29a6f15),
      containing Roidz 0.9a.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/roidz-09a/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8968
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: DeathPigeon
    permission: >-
      Captured from the unchanged roidz-09a.hqx archive running in Systemless.
---

![Roidz 0.9a gameplay](incoming/roidz-09a/screenshot.png)

**Roidz 0.9a** is a 2000 Classic Macintosh Asteroids-style vector arcade game
written in Pascal by DeathPigeon. Pilot your shielded ship through space,
adjust live physics sliders for game speed, space friction, and coefficient of
restitution, and compete for the top spot on the high-score table.
