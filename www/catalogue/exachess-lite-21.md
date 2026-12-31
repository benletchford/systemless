---
id: exachess-lite-21
kind: game
title: "ExaChess Lite 2.1"
summary: >-
  Freeware classic Macintosh chess board, PGN viewer, and opening database by
  Rolf Exner featuring a 2D color board, ECO opening recognition, move-tree
  navigation, and support for ChessBase, NICBase, and PGN game archives.
developer: Rolf Exner
publisher: ExaChess
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "ExaChess_Lite 2.1/ExaChess Lite 2.1"
  screen_size:
  - 800
  - 600
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: bfb8d3b2f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged exa-chess-lite-21.hqx
      archive on 68K at 800x600 8-bit color. Boots cleanly to the ExaChess
      board window, accepts interactive drag moves (1. e4 e5 2. Nf3), updates
      the turn indicator ("Black to play") and ECO opening code ("C40"), and
      enables move navigation across 300 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9650
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/exa-chess-lite-21.hqx
    expected_sha256: b6161b9368703e9a6ec1ad0c2b23504b948121014188de7b338544102bc85360
    expected_size: 1655659
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/exa-chess-lite-21.hqx
    - https://github.com/benletchford/systemless/issues/9650
    license: Freeware (Info-Mac)
    rights_holder: Rolf Exner / ExaChess
    permission: >-
      Freeware edition of ExaChess submitted to the Info-Mac Archive by Richard
      A. Fowell on behalf of Rolf Exner with explicit permission for Info-Mac
      redistribution as the intact archive.
    notes: >-
      Original BinHex-encoded archive exa-chess-lite-21.hqx (1,655,659 bytes,
      SHA-256 b6161b9368703e9a6ec1ad0c2b23504b948121014188de7b338544102bc85360)
      containing ExaChess Lite 2.1 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/exachess-lite-21/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9650
    license: Freeware (Info-Mac)
    rights_holder: Rolf Exner / ExaChess
    permission: >-
      Captured from the unchanged exa-chess-lite-21.hqx archive running in
      Systemless on 68K.
    notes: >-
      Content-only 510x321 screenshot of ExaChess Lite 2.1 running on 68K
      showing the board after 1. e4 e5 2. Nf3 with ECO opening code C40.
---

![ExaChess Lite 2.1 gameplay screenshot showing the color chessboard after 1. e4 e5 2. Nf3 with ECO code C40](incoming/exachess-lite-21/screenshot.png)

*ExaChess Lite 2.1* is the freeware edition of **ExaChess**, a classic
Macintosh chess board, PGN viewer, and opening database by **Rolf Exner**.

Drag pieces directly on the 2D color board to play out games and variations,
inspect automatic **ECO** opening classifications in the status bar, and step
through move trees using the toolbar navigation controls.
