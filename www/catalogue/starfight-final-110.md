---
id: starfight-final-110
kind: game
title: STARFIGHT-FINAL(E) 1.1.0
summary: >-
  1998 classic Macintosh side-scrolling space shoot-'em-up by A. Takano (Cool
  Breeze Studio) featuring five stages, power-up items, and end-of-stage bosses.
developer: A. Takano (Cool Breeze Studio)
publisher: Cool Breeze Studio
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 579f41d33
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged starfight-final-110.hqx
      archive on Classic 68K. Dismisses the QuickDraw speed notice dialog,
      advances through the M2GE splash and animated title screen, starts Stage 1
      via the Z key, and verifies scrolling 256-color cloudscape gameplay with
      player ship movement, alien saucer waves, projectiles, and score/lives HUD
      across 805 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8893
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/starfight-final-110.hqx
    expected_sha256: f96fea0b0ff111aa545cf10b71f6b2f04fab54d8bb97c98e3230d49aab421315
    expected_size: 1798293
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/starfight-final-110.hqx
    - https://github.com/benletchford/systemless/issues/8893
    license: Shareware (freely redistributable unmodified)
    rights_holder: A. Takano (Cool Breeze Studio)
    permission: >-
      Submitted by the author A. Takano (at-cbs@ca2.so-net.ne.jp) to the
      Info-Mac public software archive for free redistribution.
    notes: >-
      Original BinHex archive starfight-final-110.hqx (1,798,293 bytes, SHA-256
      f96fea0b0ff111aa545cf10b71f6b2f04fab54d8bb97c98e3230d49aab421315),
      containing the STARFIGHT-FINAL(E) 1.1.0 application and graphics/sound
      resources.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/starfight-final-110/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8893
    license: Shareware (freely redistributable unmodified)
    rights_holder: A. Takano (Cool Breeze Studio)
    permission: >-
      Captured from the unchanged starfight-final-110.hqx archive running in
      Systemless.
---

![STARFIGHT-FINAL(E) 1.1.0 gameplay](incoming/starfight-final-110/screenshot.png)

**STARFIGHT-FINAL(E) 1.1.0** is a 1998 classic Macintosh side-scrolling space
shoot-'em-up by A. Takano (Cool Breeze Studio) featuring five stages, ship
power-up items, and end-of-stage bosses.
