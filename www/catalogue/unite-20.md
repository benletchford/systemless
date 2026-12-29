---
id: unite-20
kind: game
title: Unite 2.0
summary: >-
  1995 classic Macintosh shareware strategy board game by Kevin Gong based on
  Lines of Action, with color graphics, multiple boards, and computer AI.
developer: Kevin Gong
publisher: Kevin Gong
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: c17713e30
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged unite-20.hqx archive on
      classic 68K (Unite 2.0 ƒ/Unite 2.0). Verifies dismissing the shareware
      notice, Player's Name dialog, and Help window, dragging red pieces
      (b1->b3 and d1->d3), Mac AI counter-moves including capture (a7->c7 and
      h3->d3), and live turn timers with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8561
runtime:
  executable_path: Unite 2.0 ƒ/Unite 2.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/unite-20.hqx
    expected_sha256: 93f5958775db8144e8178e6a2532d5eb9e3807d34c93eb81ac6d8da4aaac2a9b
    expected_size: 182775
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/unite-20.hqx
    - https://github.com/benletchford/systemless/issues/8561
    license: Shareware (freely redistributable)
    rights_holder: Kevin Gong
    permission: >-
      Submitted directly by the author Kevin Gong
      (keving@bugs-bunny.CS.Berkeley.EDU) to Info-Mac on 6 March 1995; the
      in-app notice explicitly permits distribution by BBS's, Information
      Services, and Nonprofit User Groups.
    notes: >-
      Original BinHex archive unite-20.hqx (182,775 bytes, SHA-256
      93f5958775db8144e8178e6a2532d5eb9e3807d34c93eb81ac6d8da4aaac2a9b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/unite-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8561
    license: Shareware (freely redistributable)
    rights_holder: Kevin Gong
    permission: >-
      Captured from the unchanged unite-20.hqx archive running in Systemless.
---

![Unite 2.0 gameplay](incoming/unite-20/gameplay.png)

**Unite 2.0** is a 1995 classic Macintosh shareware strategy board game by
Kevin Gong based on *Lines of Action*. Drag pieces orthogonally or diagonally
by the exact number of pieces along the line of movement, jump over your own
pieces, capture opponent pieces, and connect all of your remaining pieces into
a single contiguous group before the Mac does.
