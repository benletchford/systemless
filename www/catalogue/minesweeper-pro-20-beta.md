---
id: minesweeper-pro-20-beta
kind: game
title: MineSweeper Pro 2.0 beta
summary: >-
  1997 classic Macintosh 68K Minesweeper puzzle game by Kentaro Tanida
  supporting modifier-free play, customizable boards up to 10,000 cells,
  stereo sound effects, and saved games.
developer: Kentaro Tanida
publisher: Kentaro Tanida
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: f56273390
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      mine-sweeper-pro-20-beta.hqx archive on 68K (MineSweeper Pro 2.0
      beta/MineSweeper Pro 2.0 beta). Verifies booting to the Difficulty
      dialog, starting an 8x8 Novice board by clicking OK, revealing a safe
      region with numbered clues (1, 2, 3) and updating the remaining-cells
      LED counter from 54 to 17, and triggering Game Over with mine reveal
      on clicking a mine, with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8838
runtime:
  executable_path: MineSweeper Pro 2.0 beta/MineSweeper Pro 2.0 beta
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
    - https://github.com/benletchford/systemless/issues/8838
    license: Freeware (freely redistributable)
    rights_holder: Kentaro Tanida
    permission: >-
      Submitted directly by the author Kentaro Tanida (aaa@interlink.or.jp)
      to the Info-Mac archive as freely redistributable freeware.
    notes: >-
      Original BinHex archive mine-sweeper-pro-20-beta.hqx (555,588 bytes,
      SHA-256
      995167bc5a072b5005aded2ea4acbd708cd5f0faeb84eef9258e985ce5e70901).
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
    - https://github.com/benletchford/systemless/issues/8838
    license: Freeware (freely redistributable)
    rights_holder: Kentaro Tanida
    permission: >-
      Captured from the unchanged mine-sweeper-pro-20-beta.hqx archive
      running in Systemless.
---

![MineSweeper Pro 2.0 beta gameplay](incoming/minesweeper-pro-20-beta/screenshot.png)

**MineSweeper Pro 2.0 beta** is a 1997 classic Macintosh 68K Minesweeper
puzzle game by Kentaro Tanida. Clear the minefield without needing modifier
keys, choose from preset difficulties or custom boards up to 10,000 cells,
and save games in progress to resume later.
