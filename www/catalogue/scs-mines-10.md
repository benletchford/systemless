---
id: scs-mines-10
kind: game
title: SCS Mines 1.0
summary: >-
  Classic Macintosh fat-binary (PowerPC and 68K) Minesweeper game by Silicon
  Creek Software featuring Easy, Average, Difficult, and Custom boards, sound effects,
  and a low-score table.
developer: Silicon Creek Software
publisher: Silicon Creek Software
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 83f2a19b3
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged SCS Mines 1.0 [FAT] BinHex
      archive on PowerPC at 800x600. Boots cleanly into the Easy 8x8 board, opens the
      Options menu to switch to the 16x16 Average (40-mine) board, flood-fills safe cells
      with colored adjacency numbers, increments the game timer, and reveals all mines
      with the game-over smiley on mine click over 225 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7821
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 83f2a19b3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SCS Mines 1.0 [FAT] BinHex
      archive on Classic 68K at 800x600. Boots cleanly into the Easy 8x8 board, flood-fills
      safe cells on click, and reveals all mines on mine click over 195 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7821
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: bcb8d3a1ac19cabc888a9053b49076ba9b3b445242aa85baadded492ae7a0042
    size_bytes: 168544
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
    - https://github.com/benletchford/systemless/issues/7821
    license: Freeware
    rights_holder: Silicon Creek Software
    permission: >-
      Author-submitted Info-Mac freeware distribution by Silicon Creek Software
      (bdavidso@commpass.awinc.com) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing SCS Mines 1.0 [FAT] (168,544
      bytes, SHA-256 bcb8d3a1ac19cabc888a9053b49076ba9b3b445242aa85baadded492ae7a0042).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: a1aba47b7f18061dee64a862cb9d5a3d081dbcb20433d0ddcd8c72d44225c488
    size_bytes: 6546
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7821
    rights_holder: Silicon Creek Software
    permission: >-
      Fresh Systemless capture from the freely redistributable SCS Mines 1.0 [FAT]
      Macintosh Info-Mac distribution.
    notes: >-
      267-by-304 content-only PowerPC gameplay capture showing the 16x16 Average
      minefield board with flood-filled safe tiles, colored adjacency numbers, 40-mine
      counter, running timer, and smiley button, with no Classic Mac menu bar or window
      chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
- https://github.com/benletchford/systemless/issues/7821
---

SCS Mines 1.0 is a classic Macintosh fat-binary (PowerPC and 68K) Minesweeper
game by Silicon Creek Software. Click tiles to uncover safe squares, use the
`Options` menu to choose between `Easy`, `Average`, `Difficult`, and `Custom`
boards or view the low-score table, and click the smiley button to start a new
game.

![SCS Mines 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/a1/a1aba47b7f18061dee64a862cb9d5a3d081dbcb20433d0ddcd8c72d44225c488.png)
