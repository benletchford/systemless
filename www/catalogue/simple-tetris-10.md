---
id: simple-tetris-10
kind: game
title: SimpleTetris 1.0
summary: >-
  Classic Macintosh 256-colour Tetris puzzle game by Kentaro Tanida featuring
  original argyle artwork, next-piece preview, smooth keyboard controls, and
  progressive levels.
developer: Kentaro Tanida
publisher: Kentaro Tanida
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: df9fd27de
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SimpleTetris 1.0 BinHex archive
      (simple-tetris-10.hqx) on Classic 68K. Boots cleanly into the 256-colour
      playfield, responds to arrow keys and Space hard-drop to land two T-tetrominoes, spawns
      the next I-tetromino with Z-tetromino preview, and runs 228 frontend ticks (828
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7674
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5523c73bcb8a695bed9e803445d0db556d00729d5ffd95dd80c44283eb475029
    size_bytes: 151487
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/simple-tetris-10.hqx
    - https://github.com/benletchford/systemless/issues/7674
    license: Freeware
    rights_holder: Kentaro Tanida
    permission: >-
      Freeware release submitted directly by the author (Kentaro Tanida,
      aaa@interlink.or.jp) to the public Info-Mac archive (/info-mac/game/arc/simple-tetris-10.hqx)
      for public distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing SimpleTetris 1.0 (151,487
      bytes, SHA-256 5523c73bcb8a695bed9e803445d0db556d00729d5ffd95dd80c44283eb475029).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 402a8788af1340556fa1c3c1a6ae84e4b41e1f2b7ae48e471d0195da4cb1d04b
    size_bytes: 4531
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7674
    rights_holder: Kentaro Tanida
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware SimpleTetris
      1.0 Macintosh distribution.
    notes: >-
      272-by-344 content-only Classic 68K gameplay capture showing SimpleTetris 1.0
      with two landed pink T-tetrominoes, a falling green I-tetromino, next-piece
      preview, and Level/Score/Rows counters, excluding the Classic Mac menu bar, window
      title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/simple-tetris-10.hqx
- https://github.com/benletchford/systemless/issues/7674
---

![SimpleTetris 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/40/402a8788af1340556fa1c3c1a6ae84e4b41e1f2b7ae48e471d0195da4cb1d04b.png)

SimpleTetris 1.0 is a classic Macintosh 256-colour Tetris game by Kentaro Tanida.
Move and rotate falling tetrominoes with the arrow keys, hard-drop pieces with
Space, and clear horizontal rows to advance through levels.
