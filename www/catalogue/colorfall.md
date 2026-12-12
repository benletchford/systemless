---
id: colorfall
kind: game
title: ColorFall 1.11
summary: >-
  Classic Macintosh color-matching falling-block puzzle game by John V. Holder
  where four-color squares drop down the playfield to form lines, diagonals, or boxes
  of four or more matching colors.
developer: John V. Holder
publisher: John V. Holder
year: 1996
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
    systemless_version: 0afaee260
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorFall 1.11 .sit archive
      (ColorFall (1.11)/ColorFall) on 68K at 800x600. Starts a new game via File -> New
      Game..., moves and drops falling 2x2 color blocks with keyboard input, lands blocks
      on the playfield, clears a 4-in-a-row match advancing SCORE from 0000000 to
      0000009, and spawns subsequent pieces with updated Next Piece preview across 1,745
      frontend ticks (2,312 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7392
runtime:
  executable_path: ColorFall (1.11)/ColorFall
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: e98a95c1c2b867e4b448e46cecedab917947696aa4f8b20f422ec9c45390b661
    size_bytes: 113595
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/ColorFall%20(1.11).sit
    - https://github.com/benletchford/systemless/issues/7392
    rights_holder: John V. Holder
    permission: "Unchanged original Macintosh StuffIt archive of ColorFall 1.11 (1994-1996). The bundled ColorFall Help resource states under Distribution: \"It's OK to upload this program to any BBS (or place on CD's) as long as the two documents accompany the game and I am sent a copy of the CD.\""
    notes: >-
      Original StuffIt archive containing ColorFall, ColorFall - Help Manual,
      ColorFall - Read Me!, and Registration (open me!) (113,595 bytes, SHA-256
      e98a95c1c2b867e4b448e46cecedab917947696aa4f8b20f422ec9c45390b661).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: cc8b163419dccf91c6e53b28d5d26941ee2d91e98868fc9e9cbe3df308e43be5
    size_bytes: 1506
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7392
    rights_holder: John V. Holder
    permission: >-
      Fresh Systemless capture from the freely redistributable ColorFall 1.11
      Macintosh application.
    notes: >-
      386-by-293 content-only 68K gameplay capture showing a landed 2x2 color block,
      an active falling block, the Next Piece preview, and SCORE 0000009 on Level 01,
      excluding window title bars, borders, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/c/
- https://github.com/benletchford/systemless/issues/7392
---

![ColorFall 1.11 gameplay](https://assets.systemless.org/catalogue/media/sha256/cc/cc8b163419dccf91c6e53b28d5d26941ee2d91e98868fc9e9cbe3df308e43be5.png)

Play **ColorFall 1.11** (1996), John V. Holder's classic Macintosh shareware
falling-block puzzle game. Position and rotate falling four-color squares to match
four or more identical colors horizontally, vertically, diagonally, or in a 2×2 box
before the stack reaches the top of the playfield.

## Controls

- **File → New Game…** — Start a new game
- **Left / Right Arrow** — Move the falling block horizontally
- **Space** — Drop the falling block
- **Options → Configure Keys…** — Customize Left, Right, Rotate, and Drop keys
