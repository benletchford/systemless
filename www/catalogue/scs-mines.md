---
id: scs-mines
kind: game
title: SCS Mines 1.0
summary: Reveal safe squares and mark the hidden mines.
developer: Silicon Creek Software
publisher: Silicon Creek Software
year: 1995
architectures:
- 68k
- ppc
default_architecture: 68k
category: Puzzle
aliases:
- /scs-mines-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-10-02"
    tester: Catalogue maintainer
    systemless_version: 0.72.0 + deterministic play runner and release browser build
    architecture: 68k
    environment: >-
      The unchanged author-submitted FAT archive launched in 68K Systemless. Clicking
      a covered square opened neighboring cells and displayed numbered mine clues. The
      release browser build fetched the same archive once, opened the 68K game, and
      the same click revealed numbered cells.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3808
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
    - https://github.com/benletchford/systemless/issues/7821
    rights_holder: Silicon Creek Software
    permission: The bundled About file calls SCS Mines freeware. It allows CD-ROM distribution
      while asking distributors to contact the author first as a courtesy. This entry offers the
      complete, unchanged author-submitted archive online without charge.
    notes: Original 168,544-byte BinHex/StuffIt archive, SHA-256 bcb8d3a1ac19cabc888a9053b49076ba9b3b445242aa85baadded492ae7a0042.
    license: Freeware
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9c77424d9fd2e72453690bfb6a2db0933b2ede9118daf6fae60e331b19b2cd2f
    size_bytes: 2947
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3808
    permission: >-
      Fresh Systemless gameplay capture from the unchanged freeware package.
      Underlying artwork remains its owner's property.
    notes: >-
      Content-only crop from the release browser build showing revealed cells and
      numbered clues.
- id: capture-scs-mines-10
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
    permission: Fresh Systemless capture from the freely redistributable SCS Mines 1.0 [FAT] Macintosh
      Info-Mac distribution.
    notes: 267-by-304 content-only PowerPC gameplay capture showing the 16x16 Average minefield
      board with flood-filled safe tiles, colored adjacency numbers, 40-mine counter, running
      timer, and smiley button, with no Classic Mac menu bar or window chrome.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/scs-mines-10.hqx
- https://github.com/benletchford/systemless/issues/7821
---

## Clear the field

![SCS Mines after revealing a square](https://assets.systemless.org/catalogue/media/sha256/9c/9c77424d9fd2e72453690bfb6a2db0933b2ede9118daf6fae60e331b19b2cd2f.png)

Click a covered square to reveal it. Numbers show how many mines touch that
square; use the clues to find the remaining safe squares. This is the original
freeware FAT release, with both 68K and PowerPC builds.
