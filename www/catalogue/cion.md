---
id: cion
kind: game
title: "Cion"
summary: >-
  Shareware classic Macintosh gravity Breakout and Arkanoid-style arcade game
  by Brendan Burns (Twelve Angry Dwarves) featuring two-dimensional paddle
  movement and Fred, an expressive android companion.
developer: Brendan Burns (Twelve Angry Dwarves)
publisher: Brendan Burns (Twelve Angry Dwarves)
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "Cion ƒ/Cion v1.0ß"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 2812482fa
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cion.hqx archive on
      Classic 68K. Boots cleanly to the High Scores screen, starts Level 1 via
      File -> New with 4 rows of bricks, paddle, ball, Fred the android
      companion, Score 0, and Lives 3, launches the ball under gravity on mouse
      click, hits a brick to increment Score from 0 to 50, and tracks paddle
      movement across 230 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9678
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cion.hqx
    expected_sha256: e987c69804e66d7290edebc25bc1c96d8351a21f8ae159d588f9012354a11577
    expected_size: 193019
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cion.hqx
    - https://github.com/benletchford/systemless/issues/9678
    license: Shareware (Info-Mac)
    rights_holder: Brendan Burns (Twelve Angry Dwarves)
    permission: >-
      Explicitly submitted to Info-Mac as shareware by author Brendan Burns
      (bburns@wso.williams.edu / Twelve Angry Dwarves).
    notes: >-
      Original BinHex-encoded archive cion.hqx (193,019 bytes, SHA-256
      e987c69804e66d7290edebc25bc1c96d8351a21f8ae159d588f9012354a11577)
      containing the Classic 68K Macintosh application Cion v1.0ß.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cion/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9678
    license: Shareware (Info-Mac)
    rights_holder: Brendan Burns (Twelve Angry Dwarves)
    permission: >-
      Captured from the unchanged cion.hqx archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 552x489 screenshot of Cion 1.0b running on Classic 68K,
      showing Level 1 active gameplay with the ball in flight, a damaged brick,
      Score 50, Lives 3, the paddle, and Fred the android companion.
---

![Cion 1.0b gameplay screenshot showing Level 1 bricks, paddle, ball in flight, score, and Fred](incoming/cion/screenshot.png)

*Cion* is a classic Macintosh shareware gravity Breakout-style arcade game by
**Brendan Burns** (**Twelve Angry Dwarves**).

Choose **File -> New** (`Cmd+N`) and click to launch the ball. Because the ball
is affected by gravity, your paddle moves freely in two dimensions so you can
control ball speed and rebound angles while **Fred**, your android companion on
the right, reacts to how well you play.
