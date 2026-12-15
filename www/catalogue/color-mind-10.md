---
id: color-mind-10
kind: game
title: ColorMind 1.0
summary: >-
  Classic Macintosh Mastermind-style color code-breaking board game by Jennifer
  Mallette with multiple backgrounds, English and French menus, and stereo sound
  effects.
developer: Jennifer Mallette
publisher: Jennifer Mallette
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9743a0951
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorMind 1.0 BinHex
      StuffIt archive on Classic 68K at 800x600. Launches into the full-screen
      ColorMind board, cycles all four color slots via the selector arrows, and
      submits guesses via My Guess!, populating the Score board rows and
      red/black/white feedback pegs over 401 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7856
runtime:
  executable_path: ColorMind
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
    expected_sha256: 8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313
    expected_size: 1842862
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
    - https://github.com/benletchford/systemless/issues/7856
    license: Shareware
    rights_holder: Jennifer Mallette
    permission: >-
      Author-submitted Info-Mac shareware distribution by Jennifer Mallette (1997)
      with explicit redistribution permission in the submission header ("Feel free
      to distribute this shareware and include it on your commercial CD-ROM.").
    notes: >-
      Original BinHex-encoded StuffIt archive containing the ColorMind fat binary
      application, verified on Classic 68K (1,842,862 bytes, SHA-256
      8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/color-mind-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7856
    rights_holder: Jennifer Mallette
    permission: >-
      Fresh Systemless capture from the freely redistributable ColorMind 1.0
      Macintosh Info-Mac distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing the ColorMind
      board after selecting four colors (yellow, orange, green, red) and
      submitting the first guess with feedback pegs, with no Classic Mac menu bar
      or outer framing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
- https://github.com/benletchford/systemless/issues/7856
---

ColorMind 1.0 is a classic Macintosh Mastermind-style board game by Jennifer
Mallette. Choose four colors from the seven-color palette and submit guesses
within ten turns, using the red, black, and white feedback pegs on the Score
board to deduce the hidden combination.

![ColorMind 1.0 gameplay](incoming/color-mind-10/gameplay.png)
