---
id: fivestones
kind: game
title: FiveStones 2.4
summary: >-
  Classic 1995 Macintosh Gomoku (Connect-Five) board game by Xin Xu supporting
  both 19x19 and 15x15 boards and multiple AI difficulty levels.
developer: Xin Xu
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: f3dfeafd6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on PowerPC. Verified boot to the FiveStones v2.4 shareware
      dialog, dismissal via Not Yet, Game -> New Game -> 19x19 opening the
      19x19 board, and five consecutive moves against the AI across 490
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9755
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: f3dfeafd6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on Classic 68K. Replayed the same shareware dismissal, 19x19
      new game, and five-move sequence against the AI across 490 frontend
      ticks with zero budget-exhausted frames and matching board state.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9755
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/00brd-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9755
    license: Shareware
    rights_holder: Xin Xu
    permission: >-
      $10 shareware submitted directly by author Xin Xu to the Info-Mac
      archive on 3 February 1995 for public distribution as a fat binary for
      both PowerPC and 68K Macintosh systems.
    notes: >-
      Original BinHex archive five-stones-24.hqx (109,973 bytes, SHA-256
      9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b)
      containing the fat-binary Macintosh application FiveStones 2.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fivestones/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9755
    license: Shareware
    rights_holder: Xin Xu
    permission: >-
      Captured from the unchanged five-stones-24.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only screenshot of FiveStones 2.4 running on PowerPC mid-game
      on a 19x19 board after five moves against the AI.
---

![FiveStones 2.4 gameplay screenshot showing a 19x19 Gomoku board mid-game](incoming/fivestones/screenshot.png)

*FiveStones 2.4* (1995) is a classic fat-binary Macintosh implementation of
Gomoku (Connect-Five) by Xin Xu. Dismiss the opening shareware notice with
**Not Yet**, choose **Game → New Game → 19x19** or **15x15**, and click board
intersections to place stones and build an unbroken line of five before the
computer does.
