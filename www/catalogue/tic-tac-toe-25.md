---
id: tic-tac-toe-25
kind: game
title: Tic-Tac-Toe 2.5
summary: >-
  Classic 1994 Macintosh 68K color tic-tac-toe game by Quade Publishing (Jeff
  Quade) supporting one-player matches against the Mac and two-player play with
  running score totals.
developer: Quade Publishing (Jeff Quade)
publisher: Quade Publishing
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: f31c6ae97
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged tic-tac-toe-25.hqx BinHex
      archive on Classic 68K. Verified dismissing the Quade Publishing splash
      dialog, rendering the color 3x3 board and Totals panel, placing X moves on
      squares 5 and 1, and receiving Mac AI O counter-moves on squares 6 and 9
      across 195 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9779
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/tic-tac-toe-25.hqx
    expected_sha256: d1b6ca40f1322e9a13e27248b802c1d3c78888e1101d03852f3a161348b991c0
    expected_size: 97313
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/tic-tac-toe-25.hqx
    - https://github.com/benletchford/systemless/issues/9779
    license: Shareware
    rights_holder: Quade Publishing (Jeff Quade)
    permission: >-
      Author-submitted Info-Mac shareware distribution by Jeff Quade
      (jquade@bigfoot.com) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive tic-tac-toe-25.hqx (97,313 bytes,
      SHA-256 d1b6ca40f1322e9a13e27248b802c1d3c78888e1101d03852f3a161348b991c0)
      containing the Classic 68K Macintosh application TicTacToe 2.5.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/tic-tac-toe-25/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9779
    license: Shareware
    rights_holder: Quade Publishing (Jeff Quade)
    permission: >-
      Captured from the unchanged tic-tac-toe-25.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      487-by-292 content-only screenshot of Tic-Tac-Toe 2.5 running on Classic
      68K showing the color 3x3 board and Totals panel after exchanging opening
      moves with the Mac opponent.
---

![Tic-Tac-Toe 2.5 gameplay screenshot showing the color 3x3 board and Totals panel after opening moves](incoming/tic-tac-toe-25/screenshot.png)

*Tic-Tac-Toe 2.5* is a 1994 Classic 68K Macintosh board game by Quade
Publishing (Jeff Quade). Players can challenge the Mac AI or play head-to-head
in two-player mode on a color 3x3 grid while tracking Player 1, Player 2, Mac,
and Cats (draw) totals.
