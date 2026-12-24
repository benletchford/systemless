---
id: snow-col-pseudo-checkers
kind: game
title: Pseudo Checkers (Snow College)
summary: >-
  1995 classic Macintosh Checkers board game created as a Computer Science 112
  class project at Snow College, with drag-and-drop piece movement on an 8x8
  checkerboard.
developer: Snow College CS 112
publisher: Snow College
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 17ad89a92
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      snow-col-pseudo-checkers.hqx archive on Classic 68K. Boots cleanly to the
      8x8 checkerboard (pseudo Checkers 1.0G), accepts drag-and-drop moves for
      both white and black checkers, and redraws the board cleanly across 180
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8901
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-pseudo-checkers.hqx
    expected_sha256: c62ad140781aa7727317a651167d6876f8bee8b68350d4d69556137c85f8c309
    expected_size: 217504
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-pseudo-checkers.hqx
    - https://github.com/benletchford/systemless/issues/8901
    license: Freeware (submitted to Info-Mac)
    rights_holder: Snow College CS 112
    permission: >-
      Submitted by Mark Gardner (Snow College CS 112) to the Info-Mac archive
      on 7 June 1995 for public freeware distribution.
    notes: >-
      Original BinHex archive snow-col-pseudo-checkers.hqx (217,504 bytes,
      SHA-256 c62ad140781aa7727317a651167d6876f8bee8b68350d4d69556137c85f8c309),
      containing the Classic 68K pseudo Checkers 1.0G application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/snow-col-pseudo-checkers/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8901
    license: Freeware (submitted to Info-Mac)
    rights_holder: Snow College CS 112
    permission: >-
      Captured from the unchanged snow-col-pseudo-checkers.hqx archive running
      in Systemless.
---

![Pseudo Checkers (Snow College) gameplay](incoming/snow-col-pseudo-checkers/screenshot.png)

**Pseudo Checkers (Snow College)** is a 1995 classic Macintosh Checkers board
game created as a Computer Science 112 class project at Snow College. Drag
checkers diagonally across the 8x8 board to play.
