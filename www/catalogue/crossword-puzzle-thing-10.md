---
id: crossword-puzzle-thing-10
kind: game
title: Crossword Puzzle Thing 1.0
summary: >-
  1995 PowerPC Macintosh interactive crossword puzzle generator by David T.
  Palmer that builds and lets you customize crossword grids from a starting
  word.
developer: David T. Palmer
publisher: David T. Palmer
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 5c2ccd0aa
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged
      crossword-puzzle-thing.hqx archive on PowerPC. Boots cleanly to the
      CrosswordPuzzleThing console window, accepts a starting word via keyboard
      input ("mac" + Return), places the word into the crossword grid, and
      updates the puzzle status across 321 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8909
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crossword-puzzle-thing.hqx
    expected_sha256: f36b620c543ba0fe609e0a897143edc871076b3990e2b63f07ee793d3fd1f9a0
    expected_size: 271871
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crossword-puzzle-thing.hqx
    - https://github.com/benletchford/systemless/issues/8909
    license: Shareware (submitted to Info-Mac)
    rights_holder: David T. Palmer
    permission: >-
      Submitted by David T. Palmer (dpalmer@ucsd.edu) to the Info-Mac archive
      with explicit notice that the included file may be distributed freely.
    notes: >-
      Original BinHex archive crossword-puzzle-thing.hqx (271,871 bytes,
      SHA-256 f36b620c543ba0fe609e0a897143edc871076b3990e2b63f07ee793d3fd1f9a0),
      containing the PowerPC The CrosswordPuzzleThing 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/crossword-puzzle-thing-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8909
    license: Shareware (submitted to Info-Mac)
    rights_holder: David T. Palmer
    permission: >-
      Captured from the unchanged crossword-puzzle-thing.hqx archive running in
      Systemless.
---

![Crossword Puzzle Thing 1.0 gameplay](incoming/crossword-puzzle-thing-10/screenshot.png)

**Crossword Puzzle Thing 1.0** is a 1995 PowerPC Macintosh interactive
crossword puzzle generator by David T. Palmer. Enter a starting word to build a
crossword grid and interactively refine the puzzle as it is constructed.
