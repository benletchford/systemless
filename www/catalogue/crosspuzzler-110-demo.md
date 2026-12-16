---
id: crosspuzzler-110-demo
kind: game
title: CrossPuzzler 1.10 Demo
summary: >-
  Classic Macintosh 68K crossword puzzle builder and player by Patrick J.
  Stevenson (Focus Development Corporation) featuring linked Across/Down clue
  tables, a 13x13 interactive puzzle grid, and a word-list generator.
developer: Patrick J. Stevenson
publisher: Focus Development Corporation
year: 1994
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
    systemless_version: b702b94f3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged CrossPuzzler 1.10 Demo
      BinHex archive on Classic 68K at 800x600. Launches cleanly to the splash
      screen; clicking to dismiss, choosing File -> New -> Crossword Puzzle, and
      typing MACINTOSH fills squares 1-9 across the 13x13 grid while advancing
      the active yellow cursor to square 10 across 237 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7936
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cross-puzzler.hqx
    expected_sha256: c7b217f788c61ea2aad9fd6625eb031ac9a21c5f708f79573b2f57aaa4849542
    expected_size: 193394
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cross-puzzler.hqx
    - https://github.com/benletchford/systemless/issues/7936
    license: Demo
    rights_holder: Patrick J. Stevenson / Focus Development Corporation
    permission: >-
      Freely redistributable Info-Mac demo distribution of CrossPuzzler 1.10.
    notes: >-
      Original BinHex-encoded Classic 68K Macintosh application CrossPuzzler
      Version 1.10 Demo by Patrick J. Stevenson, Focus Development Corporation
      (193,394 bytes, SHA-256
      c7b217f788c61ea2aad9fd6625eb031ac9a21c5f708f79573b2f57aaa4849542).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/crosspuzzler-110-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7936
    rights_holder: Patrick J. Stevenson / Focus Development Corporation
    permission: >-
      Fresh Systemless capture from the freely redistributable CrossPuzzler 1.10
      Demo Macintosh Info-Mac distribution.
    notes: >-
      800-by-580 content-only Classic 68K gameplay capture showing the Across
      Clues, Down Clues, and 13x13 crossword puzzle grid with MACINTOSH entered
      in squares 1-9, excluding the Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cross-puzzler.hqx
- https://github.com/benletchford/systemless/issues/7936
---

CrossPuzzler 1.10 Demo is a 1994 Classic Macintosh crossword puzzle builder and
player by Patrick J. Stevenson of Focus Development Corporation. Dismiss the
splash screen and choose `File -> New -> Crossword Puzzle` (or `Word List`) to
create and edit crossword grids alongside linked Across and Down clue tables.

![CrossPuzzler 1.10 Demo gameplay](incoming/crosspuzzler-110-demo/screenshot.png)
