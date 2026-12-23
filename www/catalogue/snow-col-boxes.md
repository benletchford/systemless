---
id: snow-col-boxes
kind: game
title: Boxes (Snow College)
summary: >-
  1995 classic Macintosh Dots and Boxes board game created as a Computer
  Science 112 class project at Snow College, with mouse-driven line drawing
  and selectable player marks.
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
    systemless_version: 13e77d371
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged snow-col-boxes.hqx
      archive on Classic 68K. Boots cleanly to the 3x3 Dots and Boxes board,
      accepts mouse clicks to draw edges and mark claimed boxes with @ across
      306 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8878
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-boxes.hqx
    expected_sha256: dc92b804f1e9fa3559a6028d96f8f0db8aa1daf436aabe327df5880194636c69
    expected_size: 69481
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/snow-col-boxes.hqx
    - https://github.com/benletchford/systemless/issues/8878
    license: Freeware (submitted to Info-Mac)
    rights_holder: Snow College CS 112
    permission: >-
      Submitted by Mark Gardner (Snow College CS 112) to the Info-Mac archive
      for public freeware distribution.
    notes: >-
      Original BinHex archive snow-col-boxes.hqx (69,481 bytes, SHA-256
      dc92b804f1e9fa3559a6028d96f8f0db8aa1daf436aabe327df5880194636c69),
      containing the Classic 68K Boxes application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/snow-col-boxes/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8878
    license: Freeware (submitted to Info-Mac)
    rights_holder: Snow College CS 112
    permission: >-
      Captured from the unchanged snow-col-boxes.hqx archive running in
      Systemless.
---

![Boxes (Snow College) gameplay](incoming/snow-col-boxes/screenshot.png)

**Boxes (Snow College)** is a 1995 classic Macintosh Dots and Boxes game
created as a Computer Science 112 class project at Snow College. Click between
adjacent dots to draw edges and claim completed boxes with your chosen mark.
