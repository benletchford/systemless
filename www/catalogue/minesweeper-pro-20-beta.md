---
id: minesweeper-pro-20-beta
kind: game
title: "MineSweeper Pro 2.0 beta"
summary: >-
  Classic Macintosh 68K color Minesweeper puzzle game by Kentaro Tanida
  featuring customizable boards up to 10,000 tiles, modifier-free controls,
  stereo sound effects, and saved games.
developer: Kentaro Tanida
publisher: Kentaro Tanida
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "MineSweeper Pro 2.0 beta/MineSweeper Pro 2.0 beta"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: c68cc8369
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      mine-sweeper-pro-20-beta.hqx archive on Classic 68K (MineSweeper Pro 2.0
      beta/MineSweeper Pro 2.0 beta). Boots cleanly to the Difficulty dialog,
      starts an 8x8 Novice game on clicking OK, and responds to board clicks by
      flood-filling safe regions, revealing numbered cells, incrementing the
      timer (0 to 4), decrementing remaining safe cells (54 to 7), and playing
      sound effects across 594 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9001
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mine-sweeper-pro-20-beta.hqx
    expected_sha256: 995167bc5a072b5005aded2ea4acbd708cd5f0faeb84eef9258e985ce5e70901
    expected_size: 555588
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mine-sweeper-pro-20-beta.hqx
    - https://github.com/benletchford/systemless/issues/9001
    license: Freeware / Shareware (Author-submitted to Info-Mac)
    rights_holder: Kentaro Tanida
    permission: >-
      Author-submitted release uploaded directly to the Info-Mac archive by
      Kentaro Tanida (aaa@interlink.or.jp).
    notes: >-
      Original BinHex-encoded archive mine-sweeper-pro-20-beta.hqx (555,588
      bytes, SHA-256
      995167bc5a072b5005aded2ea4acbd708cd5f0faeb84eef9258e985ce5e70901),
      containing MineSweeper Pro 2.0 beta/MineSweeper Pro 2.0 beta.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/minesweeper-pro-20-beta/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9001
    license: Freeware / Shareware (Author-submitted to Info-Mac)
    rights_holder: Kentaro Tanida
    permission: >-
      Captured from the unchanged mine-sweeper-pro-20-beta.hqx archive running
      in Systemless.
---

![MineSweeper Pro 2.0 beta gameplay](incoming/minesweeper-pro-20-beta/screenshot.png)

**MineSweeper Pro 2.0 beta** is a classic 68K Macintosh color Minesweeper puzzle
game by Kentaro Tanida. Choose a difficulty preset or customize the board size
up to 10,000 tiles, uncover safe regions without needing modifier keys, and save
games to resume later.
