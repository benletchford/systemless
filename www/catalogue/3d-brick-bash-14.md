---
id: 3d-brick-bash-14
kind: game
title: "3D Brick Bash! 1.4"
summary: >-
  Classic Macintosh 3D perspective Breakout arcade game by Matthew Diamond
  where players bounce a ball off a floor paddle to smash overhead brick layers
  inside a brick-walled chamber.
developer: Matthew Diamond
publisher: Matthew Diamond
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 512
  - 384
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: c1d36a7f9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 3d-brick-bash-14-68k.hqx
      archive on 68K at 512x384 8-bit color. Boots cleanly to the 3D brick
      chamber, starts a new game via File -> New Game (#Balls: 3), drops the
      overhead brick layer, launches the 3D ball with floor shadow, and moves
      the paddle with mouse input across 475 frontend ticks (1047 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9169
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-brick-bash-14-68k.hqx
    expected_sha256: b660171f21bcf0e12a8f23d08f74246453cab3894b8f443b05be40faf98a5143
    expected_size: 151357
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-brick-bash-14-68k.hqx
    - https://github.com/benletchford/systemless/issues/9169
    license: Freeware (Info-Mac)
    rights_holder: Matthew Diamond
    permission: >-
      Author-submitted freeware release to the Info-Mac Archive by Matt Diamond
      (mtdiamond@erols.com), explicitly stating "This release removes shareware
      notices, making it a freeware game. O.K. to include on Info-Mac CD
      archives."
    notes: >-
      Original BinHex-encoded archive 3d-brick-bash-14-68k.hqx (151,357 bytes,
      SHA-256 b660171f21bcf0e12a8f23d08f74246453cab3894b8f443b05be40faf98a5143)
      containing the 68K Macintosh application 3D Brick Bash! 1.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-brick-bash-14/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9169
    license: Freeware (Info-Mac)
    rights_holder: Matthew Diamond
    permission: >-
      Captured from the unchanged 3d-brick-bash-14-68k.hqx archive running in
      Systemless on 68K.
    notes: >-
      Content-only 512x364 screenshot of 3D Brick Bash! 1.4 running on 68K
      showing the 3D brick chamber, overhead brick layer, flying ball with
      floor shadow, and movable floor paddle.
---

**3D Brick Bash! 1.4** is a classic Macintosh 3D perspective Breakout arcade
game by **Matthew Diamond**, originally released in 1993 and later re-released
as freeware via the Info-Mac Archive.

Choose **New Game** from the **File** menu to begin, move the mouse to slide
your paddle across the floor of the 3D chamber, and bounce the ball upward to
shatter the overhead bricks.

![3D Brick Bash! 1.4](incoming/3d-brick-bash-14/screenshot.png)
