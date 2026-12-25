---
id: simpletetris-10-beta
kind: game
title: "SimpleTetris 1.0 beta"
summary: >-
  Classic Macintosh 68K Tetris puzzle game by Kentaro Tanida featuring falling
  color tetrominoes, a next-piece preview, and level, score, and line counters.
developer: Kentaro Tanida
publisher: Kentaro Tanida
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 1f3d7a3cc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged simple-tetris-10-beta.hqx
      archive on Classic 68K at 800x600. Launches directly into live Tetris
      gameplay, responds to keypad 4/6 (move left/right), keypad 5 (rotate),
      and Space (hard drop), stacks multiple pieces, updates the Next preview,
      and runs cleanly across 220 frontend ticks (820 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9121
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/simple-tetris-10-beta.hqx
    expected_sha256: 5e46c07eaaec14c12b7bdaab148c760496a0ee3454b064f283f000b9cc999999
    expected_size: 123595
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/simple-tetris-10-beta.hqx
    - https://github.com/benletchford/systemless/issues/9121
    license: Freeware (Info-Mac)
    rights_holder: Kentaro Tanida
    permission: >-
      Author-submitted classic Macintosh freeware game
      (From: aaa@interlink.or.jp, Kentaro Tanida) distributed via the Info-Mac
      Archive with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive simple-tetris-10-beta.hqx (123,595 bytes,
      SHA-256 5e46c07eaaec14c12b7bdaab148c760496a0ee3454b064f283f000b9cc999999)
      containing the 68K Macintosh application SimpleTetris 1.0 beta.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/simpletetris-10-beta/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9121
    license: Freeware (Info-Mac)
    rights_holder: Kentaro Tanida
    permission: >-
      Captured from the unchanged simple-tetris-10-beta.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 273x344 gameplay screenshot of SimpleTetris 1.0 beta showing
      stacked tetrominoes, a falling J-piece, the next-piece preview, and
      Level, Score, and Lines counters.
---

**SimpleTetris 1.0 beta** is a classic Macintosh 68K Tetris puzzle game by
**Kentaro Tanida**, submitted to the Info-Mac Archive in May 1997.

Move falling tetrominoes left and right with keypad **4** and **6**, rotate
with keypad **5**, and drop pieces into place with **Space** to clear
horizontal lines.

![SimpleTetris 1.0 beta gameplay](incoming/simpletetris-10-beta/screenshot.png)
