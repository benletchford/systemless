---
id: fivestones-24
kind: game
title: "FiveStones 2.4"
summary: >-
  Shareware classic Macintosh Go-Moku (Connect Five) board game by Xin Xu
  featuring native PowerPC and 68K support, 19x19 and 15x15 boards, multiple
  AI difficulty levels, and save/load support.
developer: Xin Xu
publisher: Xin Xu
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
runtime:
  executable_path: "FiveStones2.4 ƒ/FiveStones2.4"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: c27b85118
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on PowerPC. Dismisses the shareware dialog, opens a 19x19 game
      via Game -> New Game -> 19x19, places player stones interactively, and
      receives AI counter-moves with the last-move indicator across 430
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9654
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: c27b85118
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on Classic 68K. Dismisses the shareware dialog, opens a 19x19
      game via Game -> New Game -> 19x19, places player stones interactively,
      and receives AI counter-moves across 430 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9654
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
    expected_sha256: 9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b
    expected_size: 109973
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
    - https://github.com/benletchford/systemless/issues/9654
    license: Shareware (Info-Mac)
    rights_holder: Xin Xu
    permission: >-
      Shareware submitted directly by author Xin Xu to the Info-Mac Archive on
      3 February 1995 for public redistribution as the intact archive.
    notes: >-
      Original BinHex-encoded archive five-stones-24.hqx (109,973 bytes,
      SHA-256 9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b)
      containing the fat PowerPC/68K application FiveStones 2.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fivestones-24/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9654
    license: Shareware (Info-Mac)
    rights_holder: Xin Xu
    permission: >-
      Captured from the unchanged five-stones-24.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 400x400 screenshot of FiveStones 2.4 running on PowerPC
      showing a 19x19 Go-Moku board mid-game with black and white stones.
---

![FiveStones 2.4 gameplay screenshot showing a 19x19 wooden Go-Moku board with black and white stones](incoming/fivestones-24/screenshot.png)

*FiveStones 2.4* is a classic Macintosh **Go-Moku** (Connect Five) board game
by **Xin Xu**, distributed as a fat binary for both PowerPC and 68K Macs.

Choose a **19x19** or **15x15** board from the **Game → New Game** menu,
adjust the computer opponent's difficulty under **Level**, and race to align
five stones in a row horizontally, vertically, or diagonally.
