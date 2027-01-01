---
id: star-roids-70
kind: game
title: "Star 'Roids 7.0"
summary: >-
  Classic 1991 Macintosh 68K Asteroids-style arcade space shooter by Jason
  Ferrara where players pilot a ship through drifting asteroid fields, firing
  weapons and using hyperspace to survive.
developer: Jason Ferrara
publisher: Jason Ferrara
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 16b0fb64b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged starroids7.sea
      self-extracting archive on Classic 68K. Verified title screen and high
      score table, Apple -> About dialog, Info -> Controls dialog, starting a
      new game via Game -> Start Game, and active gameplay (ship thrust,
      rotation, firing projectiles, and live asteroid movement) across 260
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9789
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
    - https://github.com/benletchford/systemless/issues/9789
    license: Shareware
    rights_holder: Jason Ferrara
    permission: >-
      Public $10 shareware release by Jason Ferrara distributed through classic
      Macintosh shareware archives.
    notes: >-
      Original self-extracting archive starroids7.sea (127,104 bytes, SHA-256
      39d38c40abdd84c54f4b3e2b73b9ff69d9dacc16cdc25d875d9b21bf106d70c5)
      containing Star 'Roids 7.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/star-roids-70/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9789
    license: Shareware
    rights_holder: Jason Ferrara
    permission: >-
      Captured from the unchanged starroids7.sea archive running in Systemless
      on Classic 68K.
    notes: >-
      512-by-342 content-only screenshot of Star 'Roids 7.0 running on Classic
      68K showing the player's ship firing projectiles amid drifting asteroids
      on Level 1.
---

![Star 'Roids 7.0 gameplay screenshot showing the player's ship firing amid drifting asteroids on Level 1](incoming/star-roids-70/screenshot.png)

*Star 'Roids 7.0* is a 1991 Classic 68K Macintosh Asteroids-style arcade space
shooter by Jason Ferrara (with Version 7.0 contributions by Frank Jacquette,
code optimization by George T. Talbot, and guided missile code by Mike Knauer).
Players rotate (`Z`/`X`), thrust (`/`), fire (`Shift`), and jump to hyperspace
(`Space`) to blast through waves of drifting asteroids and chase the high score
table.
