---
id: connect-4-118
kind: game
title: Connect 4 1.1.8
summary: >-
  1999 classic Macintosh Connect 4 board game by Miles Michelson featuring a
  computer opponent with multiple difficulty levels, selectable board sizes,
  piece styles, and move undo.
developer: Miles Michelson
publisher: Miles Michelson
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 4a012658d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged connect-4-118.hqx archive
      on PowerPC (Connect 4 PPC v1.1.8). Boots cleanly to the 7x6 Connect 4
      board, accepts mouse clicks in columns 4, 3, and 5 to drop red discs, and
      receives computer-opponent black disc responses across 342 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8872
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 4a012658d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged connect-4-118.hqx archive
      on Classic 68K (Connect 4 PPC v1.1.8). Boots cleanly to the 7x6 Connect 4
      board, accepts mouse clicks in columns 4, 3, and 5 to drop red discs, and
      receives computer-opponent black disc responses across 342 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8872
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/connect-4-118.hqx
    expected_sha256: 070f43785b9654dd1095b2f642c1b7c35af399914cd738d78134e8b39dcc7d7d
    expected_size: 215094
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/connect-4-118.hqx
    - https://github.com/benletchford/systemless/issues/8872
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Miles Michelson
    permission: >-
      Submitted directly by the author (milesm@csua.berkeley.edu /
      milesm@kagi.com) to the Info-Mac archive for public shareware
      distribution.
    notes: >-
      Original BinHex archive connect-4-118.hqx (215,094 bytes, SHA-256
      070f43785b9654dd1095b2f642c1b7c35af399914cd738d78134e8b39dcc7d7d),
      containing the fat PowerPC/68K Connect 4 PPC v1.1.8 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/connect-4-118/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8872
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Miles Michelson
    permission: >-
      Captured from the unchanged connect-4-118.hqx archive running in
      Systemless.
---

![Connect 4 1.1.8 gameplay](incoming/connect-4-118/screenshot.png)

**Connect 4 1.1.8** is a 1999 classic Macintosh adaptation of Connect Four by
Miles Michelson. Play against a computer opponent or a second player across
multiple board sizes, difficulty levels, and piece styles, with support for
undoing moves.
