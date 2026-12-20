---
id: chocoletters-17
kind: game
title: Chocoletters 1.7
summary: >-
  Classic 68k Macintosh shareware 6x6 letter-deduction puzzle game by Pierre
  Durand where players deduce the positions of 36 shuffled letters and digits
  by querying connecting paths across the board.
developer: Pierre Durand
publisher: Pierre Durand
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 624f391b8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged chocoletters-17.hqx
      archive on Classic 68K (Chocoletters17/Chocoletters 1.7). Verifies
      clicking "Click to start" on the title screen, completing the shareware
      countdown to dismiss the registration dialog (Soon), opening File -> New
      Game to shuffle the 36 chocolate tiles, and clicking Click to begin live
      play with the starting tile revealed on the 6x6 grid and the round timer
      running across 1,126 frontend ticks (1,692 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8502
runtime:
  executable_path: Chocoletters17/Chocoletters 1.7
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/chocoletters-17.hqx
    expected_sha256: b184707762eb55310733d97107ea2a7ab0b60341e8fd4a4b52ff96da8a3c9df3
    expected_size: 806743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/chocoletters-17.hqx
    - https://github.com/benletchford/systemless/issues/8502
    license: Shareware
    rights_holder: Pierre Durand
    permission: >-
      $10 US shareware submitted directly by the author (Pierre Durand,
      pierre07@kagi.com) for public distribution through the Info-Mac archive.
    notes: >-
      Original BinHex archive chocoletters-17.hqx (806,743 bytes, SHA-256
      b184707762eb55310733d97107ea2a7ab0b60341e8fd4a4b52ff96da8a3c9df3)
      containing the Classic 68K Chocoletters 1.7 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chocoletters-17/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8502
    license: Shareware
    rights_holder: Pierre Durand
    permission: >-
      Captured from the unchanged chocoletters-17.hqx archive running in
      Systemless.
---

![Chocoletters 1.7 gameplay](incoming/chocoletters-17/gameplay.png)

**Chocoletters 1.7** is a classic 68k Macintosh shareware logic and word puzzle
game by Pierre Durand. Players deduce how 36 chocolate-styled letters and digits
are arranged in a 6×6 grid by requesting paths between tiles and placing each
piece with as few paths and as little time as possible.
