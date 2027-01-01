---
id: puzzle-ii
kind: game
title: Puzzle II
summary: >-
  Classic Macintosh 68K Klotski-style sliding-block puzzle by Lukas Zeller in
  which players slide colored blocks around a 4x5 board to move the large red
  square from the top to the bottom.
developer: Lukas Zeller
publisher: Lukas Zeller
year: 1989
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: a42821d47
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged puzzle.sit archive on
      Classic 68K. Verified rendering the 256-color sliding-block puzzle board,
      dragging the bottom-left cyan block two squares right, and dragging the
      left horizontal lime-green bar down into the freed space, incrementing
      "Number of moves" from 0 to 2 across 120 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9775
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/puzzle.sit
    expected_sha256: 295d5a87378165b586e46c974c5213a372535444141dbc9ea960e9874cbe6029
    expected_size: 12645
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/puzzle.sit
    - https://github.com/benletchford/systemless/issues/9775
    license: Public Domain (non-commercial redistribution permitted)
    rights_holder: Lukas Zeller
    permission: >-
      The in-app About dialog explicitly states: "This program is public domain
      and you may distribute it freely for non-commercial use. Commercial
      distribution is strictly prohibited."
    notes: >-
      Original StuffIt archive puzzle.sit (12,645 bytes, SHA-256
      295d5a87378165b586e46c974c5213a372535444141dbc9ea960e9874cbe6029)
      containing the Classic 68K Macintosh application Puzzle II.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/puzzle-ii/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9775
    license: Public Domain (non-commercial redistribution permitted)
    rights_holder: Lukas Zeller
    permission: >-
      Captured from the unchanged puzzle.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Puzzle II running on Classic 68K after sliding
      two blocks and incrementing the move counter to 2.
---

![Puzzle II gameplay screenshot showing the colorful Klotski-style sliding-block puzzle board after two moves](incoming/puzzle-ii/screenshot.png)

*Puzzle II* is a classic 1989 Macintosh 68K Klotski-style sliding-block puzzle
by Lukas Zeller. Slide the colored blocks into the open spaces to guide the
large red square from the top of the board to the bottom in as few moves as
possible.
