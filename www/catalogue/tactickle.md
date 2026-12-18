---
id: tactickle
kind: game
title: TacTickle
summary: >-
  Classic 1992 Macintosh 68K strategy board game by John Lindal where two players
  slide their X and O pieces across a cramped 4x4 grid to align a winning row
  before their opponent does.
developer: John Lindal
publisher: Info-Mac Archive
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: eb1891f1d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged tac-tickle-105.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Dismisses the startup dialog,
      starts a new game via Control -> New with Cross moving first, and clicks the top-left
      X piece to slide it into row 2, column 1 on the 4x4 grid across 530 frontend
      ticks (1,097 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8241
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 07c6672f83e7881a17f8fdfa149a77cc84602ab3a129eceb7971252d0ecda655
    size_bytes: 43408
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/tac-tickle-105.hqx
    - https://github.com/benletchford/systemless/issues/8241
    license: Shareware
    rights_holder: John Lindal
    permission: >-
      Author-submitted shareware uploaded directly by John Lindal
      (jafl@Alice.Wonderland.Caltech.EDU) to the Info-Mac Archive for public redistribution.
    notes: >-
      Original BinHex-encoded archive tac-tickle-105.hqx (43,408 bytes, SHA-256
      07c6672f83e7881a17f8fdfa149a77cc84602ab3a129eceb7971252d0ecda655) containing TacTickle
      1.0.5 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1aec553f108a8c4ec4a786246f013c2744f97aabe31f1447d253f2570d1c4826
    size_bytes: 11261
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8241
    license: Shareware
    rights_holder: John Lindal
    permission: >-
      Fresh Systemless capture from the freely redistributable TacTickle 1.0.5
      Info-Mac archive distribution.
    notes: >-
      Classic 68K gameplay capture showing the 4x4 TacTickle board after Cross slides
      its top-left piece down one square.
---

**TacTickle** (v1.0.5) is a 1992 Classic 68K Macintosh abstract strategy board
game by John Lindal (Caltech) in which two players manoeuvre their X and O
pieces across a cramped 4×4 grid to align their pieces first.

Start a match from the **Control** menu, pick **Cross** or **Circle** to move
first, and click a piece followed by an adjacent empty square to slide it into
position.
