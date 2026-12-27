---
id: colormind
kind: game
title: ColorMind 1.0
summary: >-
  Classic Macintosh Mastermind-style code-breaking board game by Patrice Mallette
  with seven colors, ten-row score history, multiple backgrounds, and stereo sound
  effects.
developer: Patrice Mallette
publisher: Patrice Mallette
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /color-mind-10
- /colormind-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 46475ed96
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorMind 1.0 BinHex/StuffIt
      archive (ColorMind) on Classic 68K at 800x600. Launches directly into the 512x342
      Mastermind board, cycles peg colors using the arrow buttons, submits two distinct
      4-color guesses via My Guess!, and records both guesses with red/black/white
      feedback pegs on the Score board across 460 frontend ticks (1060 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7408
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
  executable_path: ColorMind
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
    - https://github.com/benletchford/systemless/issues/7408
    - https://github.com/benletchford/systemless/issues/7676
    - https://github.com/benletchford/systemless/issues/7627
    license: Shareware (freely redistributable)
    rights_holder: Patrice Mallette
    permission: 'Author-granted redistribution in the original Info-Mac distribution abstract
      (color-mind-10.hqx): "Feel free to distribute this shareware and include it on your commercial
      CD-ROM."'
    notes: Original BinHex-encoded StuffIt archive containing ColorMind 1.0 (1,842,862 bytes,
      SHA-256 8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 3b82a964aa12ea870caec289e7501bd9b3e4f797c6090ec5142ad52f4b42c046
    size_bytes: 42150
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7408
    rights_holder: Patrice Mallette
    permission: >-
      Fresh Systemless capture from the freely redistributable ColorMind 1.0
      Macintosh application.
    notes: >-
      512-by-342 content-only 68K gameplay capture showing two submitted four-color
      guesses and their feedback pegs on the Score board, excluding letterbox framing
      and host UI.
- id: capture-color-mind-10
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
    permission: Fresh Systemless capture from the freely redistributable shareware ColorMind 1.0
      Macintosh distribution.
    notes: 512-by-342 content-only Classic 68K gameplay capture showing ColorMind 1.0 with four
      coloured peg selectors (red, yellow, orange, green), two submitted guesses with red/black/white
      feedback pegs in the Score grid, and the seven-colour palette bar, excluding the Classic
      Mac menu bar and host UI.
- id: capture-colormind-10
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
    permission: Fresh Systemless capture from the freely redistributable shareware ColorMind 1.0
      Macintosh distribution.
    notes: 512-by-342 content-only Classic 68K gameplay capture showing ColorMind 1.0 mid-game
      after two scored guesses with feedback pegs displayed on the right, excluding the Classic
      Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
- https://github.com/benletchford/systemless/issues/7408
- https://github.com/benletchford/systemless/issues/7676
- https://github.com/benletchford/systemless/issues/7627
---

![ColorMind 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/3b/3b82a964aa12ea870caec289e7501bd9b3e4f797c6090ec5142ad52f4b42c046.png)

Play **ColorMind 1.0** (1997), **Patrice Mallette's** classic Macintosh
Mastermind-style code-breaking board game featuring seven colors, a ten-row score
history, built-in French menus, multiple backgrounds, and stereo sound effects.

## Controls

- **Up / Down arrows** — Cycle the color in each of the four guess slots
- **My Guess!** — Submit the current four-color combination and receive feedback pegs
- **Menu** — Open game options, backgrounds, and language settings
