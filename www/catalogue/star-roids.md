---
id: star-roids
kind: game
title: "Star 'Roids 7.0"
summary: >-
  Classic 1991 Macintosh Asteroids-style arcade space shooter by Jason Ferrara
  featuring rotating and thrusting ship physics, rapid-fire rail cannon,
  hyperspace jumps, customizable keyboard controls, and high-score tracking.
developer: Jason Ferrara
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 98b75e187
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged starroids7.sea archive on
      Classic 68K. Verified the animated Star 'Roids title screen, About Star
      Roids shareware dialog (Version 7.0, Copyright 1989, 1991 by Jason
      Ferrara), Info/Controls configuration dialog, starting a new game via
      Game -> Start Game, rotating (Z/X), thrusting (/), firing projectiles
      (Shift), and hyperspace (Space) across 195-250 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9715
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/starroids7.sea
    expected_sha256: 39d38c40abdd84c54f4b3e2b73b9ff69d9dacc16cdc25d875d9b21bf106d70c5
    expected_size: 127104
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/starroids7.sea
    - https://github.com/benletchford/systemless/issues/9715
    license: Shareware
    rights_holder: Jason Ferrara
    permission: >-
      Shareware distribution as stated in the in-app About Star Roids dialog
      (Version 7.0): "Copyright 1989, 1991 by Jason Ferrara. If you wish to use
      this program please send $10 to Jason Ferrara, 1032 Harvard Dr., Yardley
      Pa. 19067".
    notes: >-
      Original self-extracting archive starroids7.sea (127,104 bytes, SHA-256
      39d38c40abdd84c54f4b3e2b73b9ff69d9dacc16cdc25d875d9b21bf106d70c5)
      containing the Classic 68K Macintosh application Star 'Roids Version 7.0
      by Jason Ferrara (with code optimization by George T. Talbot, guided
      missile code by Mike Knauer, and Version 7.0 contributions by Frank
      Jacquette).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/star-roids/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9715
    license: Shareware
    rights_holder: Jason Ferrara
    permission: >-
      Captured from the unchanged starroids7.sea archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 512x342 screenshot of Star 'Roids 7.0 running on Classic 68K
      during Level 1 gameplay, showing the player's ship rotated and firing
      projectiles across the starfield toward drifting asteroids with Score,
      Level, and Ships HUD counters.
---

![Star 'Roids 7.0 gameplay screenshot showing the player ship rotating and firing projectiles at asteroids in deep space](incoming/star-roids/screenshot.png)

*Star 'Roids 7.0* is a classic 1991 Macintosh Asteroids-style arcade shooter by
**Jason Ferrara**, with code optimization by **George T. Talbot**, guided
missile code by **Mike Knauer**, and Version 7.0 work by **Frank Jacquette**.

Choose **Game -> Start Game** (⌘S) to launch into the asteroid field. Use
**Z** / **X** to rotate left and right, **/** to thrust, **Shift** to fire,
**Space** for hyperspace, **P** to pause, and **Q** to quit (all customizable
under **Info -> Controls...**).
