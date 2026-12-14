---
id: color-mind-10
kind: game
title: ColorMind 1.0
summary: >-
  Classic Macintosh 256-colour Mastermind-style colour-code deduction game by
  Patrice Mallette featuring seven colours, twelve-guess score tracking, built-in
  French menus, multiple backgrounds, and stereo sound effects.
developer: Patrice Mallette
publisher: Patrice Mallette
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 36719b090
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorMind 1.0 BinHex archive
      (color-mind-10.hqx) on Classic 68K. Boots cleanly into the 256-colour board,
      responds to down-arrow clicks to cycle peg colours across all four slots, submits two
      distinct guesses via "My Guess!" to record both rows in the Score grid with
      red/black/white feedback pegs, and runs 492 frontend ticks (1,092 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7676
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
    - https://github.com/benletchford/systemless/issues/7676
    license: Shareware
    rights_holder: Patrice Mallette
    permission: "Shareware release submitted to the public Info-Mac archive (/info-mac/game/brd/color-mind-10.hqx) by Patrice Mallette with explicit redistribution permission: \"Feel free to distribute this shareware and include it on your commercial CD-ROM.\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing ColorMind 1.0 (1,842,862
      bytes, SHA-256 8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d659454e117423ce4b9845843f57d43e27adb6e1c997e8d0ca196309ea04f919
    size_bytes: 35790
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7676
    rights_holder: Patrice Mallette
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware ColorMind
      1.0 Macintosh distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing ColorMind 1.0 with
      four coloured peg selectors (red, yellow, orange, green), two submitted guesses
      with red/black/white feedback pegs in the Score grid, and the seven-colour
      palette bar, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
- https://github.com/benletchford/systemless/issues/7676
---

![ColorMind 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/d6/d659454e117423ce4b9845843f57d43e27adb6e1c997e8d0ca196309ea04f919.png)

ColorMind 1.0 is a classic Macintosh 256-colour Mastermind-style colour-code
deduction game by Patrice Mallette. Cycle the four colour slots using the arrow
buttons, submit each combination with "My Guess!", and use the feedback pegs in
the Score grid to crack the hidden sequence before your twelve turns run out.
