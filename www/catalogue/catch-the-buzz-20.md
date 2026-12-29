---
id: catch-the-buzz-20
kind: game
title: Catch The Buzz 2.0
summary: >-
  Classic Macintosh arcade puzzle game by Lionel Cons that looks like Tetris, but
  challenges you to trap a fast-moving creature called the Buzz using falling
  blocks.
developer: Lionel Cons
publisher: Lionel Cons
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 0efb3d25f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Catch The Buzz 2.0 BinHex
      archive (catch-the-buzz-20.hqx) on Classic 68K. Boots to the main playfield, starts a
      game via Run -> Catch The Buzz, moves and drops falling tetrominoes with Left
      arrow and Space while the Buzz crawls across the board, updates Tempo (17 to 16) and
      Duration (0:00 to 0:03), and runs 525 frontend ticks (1,087 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7655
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
    sha256: b8172d44c27b5fc8bd8c6d63186f47bac1c370ffe78588c020c48e01f6514cd6
    size_bytes: 347161
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/catch-the-buzz-20.hqx
    - https://github.com/benletchford/systemless/issues/7655
    license: Shareware
    rights_holder: Lionel Cons
    permission: >-
      Shareware release submitted directly by the author Lionel Cons
      (cons@dxcern.cern.ch) on 8 May 1995 to the public Info-Mac archive
      (/info-mac/game/arc/catch-the-buzz-20.hqx) for free public distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Catch The Buzz 2.0 (Classic
      68K) and documentation (347,161 bytes, SHA-256
      b8172d44c27b5fc8bd8c6d63186f47bac1c370ffe78588c020c48e01f6514cd6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c8a15e794a3391816b4620fef0ac23fb33085f2d1d853c19db22f1ba2f56c1cf
    size_bytes: 13866
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7655
    rights_holder: Lionel Cons
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Catch The
      Buzz 2.0 Macintosh distribution.
    notes: >-
      512-by-322 content-only Classic 68K gameplay capture showing Catch The Buzz 2.0
      in active play with falling green tetrominoes, the Buzz in the center of the
      playfield, Score, Count, Tempo 16, and Duration 0:03, excluding the Classic Mac menu
      bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/catch-the-buzz-20.hqx
- https://github.com/benletchford/systemless/issues/7655
---

![Catch The Buzz 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/c8/c8a15e794a3391816b4620fef0ac23fb33085f2d1d853c19db22f1ba2f56c1cf.png)

Catch The Buzz 2.0 is a classic Macintosh arcade puzzle game by Lionel Cons
that uses Ingemar Ragnemalm's Sprite Animation Toolkit (SAT). While it looks
like Tetris at first glance, the objective is to trap a fast-moving creature
called the Buzz inside the playfield using falling blocks.
