---
id: meander
kind: game
title: Meander
summary: >-
  Classic 1990 Macintosh sliding-tile path-connection puzzle game by Joel Bender
  featuring 5x5 to 11x11 boards, optional bridge tiles, and Beginner/Advanced
  computer opponents.
developer: Joel Bender
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 8a00d322d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged meander.sit archive on
      Classic 68K. Verified boot to the About box, dismissal, File -> New Game
      Options dialog (5x5 to 11x11 board sizes, 2 Players / Beginner / Advanced
      modes, and bridge options), starting a 9x9 game against the Beginner AI,
      and sliding tiles into the hole with immediate AI counter-moves and
      meandering path updates across 250 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9735
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/meander.sit
    expected_sha256: fed78c72f1d857ab2f5c29c1f8ce1d116bcfae82bee3430cb5689ad1a140c7f8
    expected_size: 17121
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/meander.sit
    - https://github.com/benletchford/systemless/issues/9735
    license: Freeware
    rights_holder: Joel Bender
    permission: >-
      Freeware distribution as stated in the bundled Meander/ReadMe and About
      box ("Meander 1.0 — A simple game from the archives of Joel Bender. Send
      comments to me at the following address: 45 Sunset West Circle, Ithaca, NY
      14850"), freely archived on ftp.funet.fi with no shareware fee.
    notes: >-
      Original StuffIt archive meander.sit (17,121 bytes, SHA-256
      fed78c72f1d857ab2f5c29c1f8ce1d116bcfae82bee3430cb5689ad1a140c7f8)
      containing the Classic 68K Macintosh application Meander 1.0 and
      Meander/ReadMe by Joel Bender.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/meander/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9735
    license: Freeware
    rights_holder: Joel Bender
    permission: >-
      Captured from the unchanged meander.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 179x197 screenshot of Meander 1.0 running on Classic 68K
      showing a 9x9 board mid-game with meandering paths formed after player and
      Beginner AI moves.
---

![Meander 1.0 gameplay screenshot showing a 9x9 sliding-tile board with meandering paths](incoming/meander/screenshot.png)

*Meander* is a 1990 Macintosh freeware sliding-tile strategy puzzle game by
**Joel Bender**.

Click past the opening About box and choose **File → New** (`⌘N`) to configure
the board size (`5 × 5` through `11 × 11`), opponent (`2 Players`, `Beginner`,
or `Advanced`), and optional bridge tiles (`No Bridge`, `2 Bridges`, or
`4 Bridges`). Click any tile in the same row or column as the gray hole to
slide pieces into the hole; the first player to connect any two sides of the
board with a meandering line passing through at least two blocks wins.
