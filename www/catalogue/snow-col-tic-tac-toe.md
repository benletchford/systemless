---
id: snow-col-tic-tac-toe
kind: game
title: "Tic Tac Toe 1.1 (Snow College)"
summary: >-
  1995 classic 68K Macintosh Tic-Tac-Toe game by Joel "Jota Grande" Weight,
  created as a Computer Science 112 final project at Snow College, with bold
  hand-drawn X and O marks on a 3x3 board.
developer: "Joel Weight"
publisher: "Snow College"
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: b40ebb55f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (snow-col-tic-tac-toe.hqx, Tic Tac Toe ƒ/Tic Tac Toe 1.1) on Classic 68K
      at 800x600. Boots cleanly to the 3x3 board window (Untitled 0), displays
      the About dialog cleanly, and plays a full 6-turn match alternating X and
      O marks across the 3x3 grid with zero budget-exhausted frames across 306
      frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9478
runtime:
  executable_path: "Tic Tac Toe ƒ/Tic Tac Toe 1.1"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-tic-tac-toe.hqx
    expected_sha256: f264a26423fab5a7deb8f86d209ae22fd31c051de4db2afe27e052de6d4fd07f
    expected_size: 84609
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-tic-tac-toe.hqx
    - https://github.com/benletchford/systemless/issues/9478
    license: Freeware (Postcardware, submitted to Info-Mac)
    rights_holder: "Joel Weight"
    permission: >-
      Submitted by Mark Gardner (Snow College CS 112, instructor Russell Baird)
      to the Info-Mac archive (/info-mac/game/brd/) on 7 June 1995 for public
      freeware/postcardware distribution.
    notes: >-
      Original BinHex archive snow-col-tic-tac-toe.hqx (84,609 bytes, SHA-256
      f264a26423fab5a7deb8f86d209ae22fd31c051de4db2afe27e052de6d4fd07f),
      containing the Classic 68K Tic Tac Toe 1.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/snow-col-tic-tac-toe/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9478
    license: Freeware (Postcardware, submitted to Info-Mac)
    rights_holder: "Joel Weight"
    permission: >-
      Fresh Systemless capture from the unchanged snow-col-tic-tac-toe.hqx
      archive.
    notes: >-
      280x280 content-only 68K gameplay capture showing an active 3x3 match with
      hand-drawn X and O marks.
---

![Tic Tac Toe 1.1 (Snow College) gameplay](incoming/snow-col-tic-tac-toe/screenshot.png)

**Tic Tac Toe 1.1 (Snow College)** is a 1995 classic 68K Macintosh Tic-Tac-Toe
game written by Joel "Jota Grande" Weight as a final project for Computer
Science 112 at Snow College in Ephraim, Utah.

Click any square on the 3x3 grid to alternate placing bold hand-drawn X and O
marks.
