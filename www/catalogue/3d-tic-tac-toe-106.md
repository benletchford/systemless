---
id: 3d-tic-tac-toe-106
kind: game
title: "3D Tic-Tac-Toe 1.0.6"
summary: >-
  Classic 68K Macintosh 4x4x4 three-dimensional Tic-Tac-Toe by John Lindal,
  rendered in 3D perspective with human vs. computer, two-player, and
  computer-vs.-computer modes.
developer: "John Lindal"
publisher: "John Lindal"
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 1822fbf6b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (3dtictactoe1.0.6.sea/3D Tic-Tac-Toe 1.0.6) on 68K at 800x600. Boots
      cleanly to the shareware splash dialog, dismisses on OK, starts a new
      game via Control -> New Game and confirms "Do you want to go first?" ->
      Yes, and plays 3 full turns against the computer AI across the four 4x4
      perspective planes with zero budget-exhausted frames across 570 frontend
      ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9461
runtime:
  executable_path: "3dtictactoe1.0.6.sea/3D Tic-Tac-Toe 1.0.6"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/tic-tac-toe-3d-106.hqx
    expected_sha256: f06e9b03d14c0e6b6484df97840539b73e26a2a11cf9953141aa0a62b10c04fc
    expected_size: 71734
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/tic-tac-toe-3d-106.hqx
    - https://github.com/benletchford/systemless/issues/9461
    license: Shareware
    rights_holder: "John Lindal"
    permission: >-
      Classic Macintosh shareware submitted directly by author John Lindal
      (jafl@Alice.Wonderland.Caltech.EDU) to the Info-Mac Archive
      (/info-mac/game/brd/) for public redistribution.
    notes: >-
      Original BinHex archive tic-tac-toe-3d-106.hqx (71,734 bytes, SHA-256
      f06e9b03d14c0e6b6484df97840539b73e26a2a11cf9953141aa0a62b10c04fc)
      containing 3dtictactoe1.0.6.sea/3D Tic-Tac-Toe 1.0.6 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-tic-tac-toe-106/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9461
    license: Shareware
    rights_holder: "John Lindal"
    permission: >-
      Fresh Systemless capture from the unchanged 3D Tic-Tac-Toe 1.0.6
      Info-Mac distribution.
    notes: >-
      224x304 content-only 68K gameplay capture showing an active 4x4x4 match
      with X and O pieces placed across the 3D perspective planes.
---

![3D Tic-Tac-Toe 1.0.6 gameplay](incoming/3d-tic-tac-toe-106/screenshot.png)

**3D Tic-Tac-Toe 1.0.6** is a classic 68K Macintosh implementation of 4x4x4
three-dimensional Tic-Tac-Toe by John Lindal.

Place your marks across four stacked 4x4 perspective planes to complete a line
of four horizontally, vertically, or diagonally through 3D space—play against
the computer AI, challenge a friend, or watch the computer play itself.
