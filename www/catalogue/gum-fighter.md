---
id: gum-fighter
kind: game
title: Gum Fighter
summary: >-
  Classic Macintosh 68K shareware arcade shooter by Darren Gunton (Cyberactive),
  where you blast fast-moving 3D gum balls across three levels and countries.
developer: Darren Gunton
publisher: Cyberactive
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 70e7a53c9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gum-fighter.hqx archive
      on 68K (Gum Figher folder/Gum Fighter). Verifies the shareware screen,
      clicking the gum ball to reach the title screen, clicking the brick to
      start Level 1, and shooting a gum ball target with score and ammo updates
      across 478 frontend ticks (1,078 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8480
runtime:
  executable_path: Gum Figher folder/Gum Fighter
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/gum-fighter.hqx
    expected_sha256: b888145649eb22646858f3659340a220395500524ca6548d27da2d97668ec04c
    expected_size: 925153
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/gum-fighter.hqx
    - https://github.com/benletchford/systemless/issues/8480
    license: Shareware
    rights_holder: Darren Gunton
    permission: >-
      Explicitly labeled Shareware in-game and submitted directly by author
      Darren Gunton (GUNTON@hba.trumpet.com.au, Cyberactive, Tasmania) to the
      public Info-Mac archive.
    notes: >-
      Original BinHex archive gum-fighter.hqx (925,153 bytes, SHA-256
      b888145649eb22646858f3659340a220395500524ca6548d27da2d97668ec04c)
      containing the 68K Gum Fighter MacroMind Director application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gum-fighter/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8480
    license: Shareware
    rights_holder: Darren Gunton
    permission: >-
      Captured from the unchanged gum-fighter.hqx archive running in Systemless.
---

![Gum Fighter gameplay](incoming/gum-fighter/gameplay.png)

**Gum Fighter** is a classic Macintosh 68K shareware arcade shooter created by
Darren Gunton (Cyberactive) in 1995 using MacroMind Director, MacroModel, and
Photoshop. Take aim and shoot down fast-moving 3D gum balls across three
increasingly challenging levels and countries before running out of ammo.
