---
id: colormind-10
kind: game
title: ColorMind 1.0
summary: >-
  Classic Macintosh Mastermind-style color code-breaking board game by Patrice
  Mallette. Deduce the hidden four-color combination within ten guesses using red,
  black, and white feedback pegs.
developer: Patrice Mallette
publisher: Info-Mac
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 6d3979bf9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorMind 1.0 BinHex archive
      (color-mind-10.hqx) on Classic 68K. Boots to the 256-color Mastermind board, cycles
      color pegs with the arrow controls, and submits multiple scored guesses across
      465 frontend ticks (1,065 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7627
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313
    size_bytes: 1842862
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
    - https://github.com/benletchford/systemless/issues/7627
    license: Shareware
    rights_holder: Patrice Mallette
    permission: >-
      Shareware submitted directly by the author Patrice Mallette to the Info-Mac
      archive (/info-mac/game/brd/color-mind-10.hqx, June 1997) with explicit
      redistribution permission ("Feel free to distribute this shareware and include it on your
      commercial CD-ROM.").
    notes: >-
      Original BinHex-encoded archive containing the ColorMind 1.0 FAT binary for
      Classic Macintosh (1,842,862 bytes, SHA-256
      8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 631eaadbd396965f9aff86f11e86146c76c54746eb1af767d1a912b41b3e8cb3
    size_bytes: 35781
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7627
    rights_holder: Patrice Mallette
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware ColorMind
      1.0 Macintosh distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing ColorMind 1.0
      mid-game after two scored guesses with feedback pegs displayed on the right,
      excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
- https://github.com/benletchford/systemless/issues/7627
---

![ColorMind 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/63/631eaadbd396965f9aff86f11e86146c76c54746eb1af767d1a912b41b3e8cb3.png)

ColorMind 1.0 is a classic Macintosh Mastermind-style code-breaking game by
Patrice Mallette. Choose four colors from the seven-color palette using the
arrow buttons and click **My Guess!** to receive feedback pegs showing how many
colors are in the exact position or present elsewhere in the hidden code.
