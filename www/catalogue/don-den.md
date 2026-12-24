---
id: don-den
kind: game
title: DonDen
summary: >-
  Classic PowerPC Macintosh strategy board game by Ichikawa Shinji (RedShirt
  Studio) that twists Tic-Tac-Toe and Gomoku by requiring players to place and
  reposition tokens across a 4x4 board against the Mac AI or another human.
developer: Ichikawa Shinji (RedShirt Studio)
publisher: RedShirt Studio
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: ad419118b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged don-den.hqx archive on
      PowerPC. Launches cleanly to the DonDen title dialog, opens the mode
      selection dialog (Mac plays first, You play first, Man vs. Man, Mac vs
      Mac), enters the 4x4 game board, accepts dragging a red token onto the
      grid, and responds with the Mac AI placing its blue token across 480
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8938
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/don-den.hqx
    expected_sha256: d7401ec0e6fc84b3d47968fe4021c706863d3b90ba4aa452dd649d76e3e8fe45
    expected_size: 235336
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/don-den.hqx
    - https://github.com/benletchford/systemless/issues/8938
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Ichikawa Shinji (RedShirt Studio)
    permission: >-
      Author-submitted shareware uploaded directly to the Info-Mac archive by
      Ichikawa Shinji (RedShirt Studio, redshirt@rb3.so-net.ne.jp) for
      unregistered evaluation.
    notes: >-
      Original BinHex archive don-den.hqx (235,336 bytes, SHA-256
      d7401ec0e6fc84b3d47968fe4021c706863d3b90ba4aa452dd649d76e3e8fe45),
      containing the PowerPC DonDen application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/don-den/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8938
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Ichikawa Shinji (RedShirt Studio)
    permission: >-
      Captured from the unchanged don-den.hqx archive running in Systemless.
---

![DonDen gameplay](incoming/don-den/screenshot.png)

**DonDen** is a PowerPC Macintosh strategy board game by Ichikawa Shinji
(RedShirt Studio). Built as a tactical twist on Tic-Tac-Toe and Gomoku, players
place and move tokens across a 4x4 grid—and must reposition an opponent's token
each turn—in human-vs-Mac, human-vs-human, or Mac-vs-Mac modes.
