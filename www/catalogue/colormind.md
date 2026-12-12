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
    license: Shareware (freely redistributable)
    rights_holder: Patrice Mallette
    permission: "Author-granted redistribution in the original Info-Mac distribution abstract (color-mind-10.hqx): \"Feel free to distribute this shareware and include it on your commercial CD-ROM.\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing ColorMind 1.0 (1,842,862
      bytes, SHA-256 8b397aeed57d5706b41767e6d12f32262c6143f2f05a4544632eab98f0bb0313).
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
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/color-mind-10.hqx
- https://github.com/benletchford/systemless/issues/7408
---

![ColorMind 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/3b/3b82a964aa12ea870caec289e7501bd9b3e4f797c6090ec5142ad52f4b42c046.png)

Play **ColorMind 1.0** (1997), **Patrice Mallette's** classic Macintosh
Mastermind-style code-breaking board game featuring seven colors, a ten-row score
history, built-in French menus, multiple backgrounds, and stereo sound effects.

## Controls

- **Up / Down arrows** — Cycle the color in each of the four guess slots
- **My Guess!** — Submit the current four-color combination and receive feedback pegs
- **Menu** — Open game options, backgrounds, and language settings
