---
id: querkz-150
kind: game
title: "Querkz 1.5.0"
summary: >-
  Fast-paced 3D falling-block arcade puzzle game by Judah Software where
  players steer twin paddles with the mouse to switch falling textured blocks
  into four-in-a-row detonations and clear each level.
developer: Adam Winiecki (Judah Software)
publisher: Judah Software
year: 1999
architectures:
- ppc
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
    systemless_version: 4943e29a4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged querkz-15.hqx archive
      on PowerPC at 800x600. Boots cleanly through the Judah Software splash,
      Querkz title screen, and animated 3D Querkz Instructionz pages to the
      main menu, starts a New Game from the Game menu, and runs full-screen
      3D textured falling-block gameplay with mouse paddle movement, block
      switching, four-in-a-row detonation, and live HUD updates (Score, Bonus,
      Damage, Disintegrate) across 1,142 frontend ticks (1,106 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9231
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/querkz-15.hqx
    expected_sha256: 1aabfb65654e406df55d05da4d13702bd711cd7018201d77e02ccf4381f8461f
    expected_size: 4253836
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/querkz-15.hqx
    - https://github.com/benletchford/systemless/issues/9231
    license: Shareware (Judah Software / Info-Mac)
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Author-submitted classic Macintosh shareware 3D arcade puzzle game
      (From: judahsw@ixpres.com, Judah Software) distributed via the Info-Mac
      Archive with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive querkz-15.hqx (4,253,836 bytes, SHA-256
      1aabfb65654e406df55d05da4d13702bd711cd7018201d77e02ccf4381f8461f)
      containing the PowerPC Macintosh application Querkz 1.5.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/querkz-150/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9231
    license: Shareware (Judah Software / Info-Mac)
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Captured from the unchanged querkz-15.hqx archive running in Systemless
      on PowerPC.
    notes: >-
      Content-only 800x600 gameplay screenshot of Querkz 1.5.0 showing
      falling 3D textured blocks, mouse-controlled paddles, and the live
      Impact/Score/Bonus/Damage/Disintegrate HUD.
---
