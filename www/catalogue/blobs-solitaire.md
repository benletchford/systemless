---
id: blobs-solitaire
kind: game
title: Blobs Solitaire 1.1
summary: >-
  Classic PowerPC Macintosh Peg Solitaire puzzle game by NetCent Communications
  (NCBuy Development) featuring 40 beginner-to-advanced boards of animated blobs.
developer: NetCent Communications
publisher: NCBuy Entertainment Network
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 41a59e43b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged blobs.hqx archive on PowerPC at
      800x600. Boots past the NCBuy Entertainment Network intro and Blobs v1.1 title
      screen into Level 1 of 40, drags blobs to perform two consecutive Peg Solitaire
      jumps (removing each jumped blob), and switches to Level 2 of 40 across 1,100
      frontend ticks (1,100 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8363
runtime:
  executable_path: blobs
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4a1cec26349646b9cecf16af953213d07fe1d500104b4f7e8c2e48c01681c3d3
    size_bytes: 487622
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/blobs.hqx
    - https://github.com/benletchford/systemless/issues/8363
    license: Freeware
    rights_holder: NetCent Communications
    permission: "Author-submitted classic Macintosh freeware distributed via the Info-Mac Archive by Keith McLeod (NCBuy Development). Submission header explicitly grants: \"May be distributed freely, online or via CD-ROM providing that the software is not altered.\""
    notes: >-
      Original BinHex-encoded archive blobs.hqx (487,622 bytes, SHA-256
      4a1cec26349646b9cecf16af953213d07fe1d500104b4f7e8c2e48c01681c3d3) containing the PowerPC
      executable blobs.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 90407ab38395769d68f6671f3691237511ba98319bf9189c2d69e4233d87e496
    size_bytes: 42537
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8363
    license: Freeware
    rights_holder: NetCent Communications
    permission: >-
      Fresh Systemless capture from the freely redistributable Blobs Solitaire 1.1
      Info-Mac freeware distribution.
    notes: >-
      PowerPC 550x400 content-only gameplay capture of Blobs Solitaire 1.1 on Level 1
      of 40 after two consecutive Peg Solitaire jumps.
---

![Blobs Solitaire 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/90/90407ab38395769d68f6671f3691237511ba98319bf9189c2d69e4233d87e496.png)

**Blobs Solitaire 1.1** is a classic PowerPC Macintosh Peg Solitaire puzzle game
by **NetCent Communications** (**NCBuy Entertainment Network**).

Drag a blob directly over an adjacent blob onto an empty platform to make the
jumped blob disappear. Clear each board down to a single remaining blob across
40 beginner-to-advanced levels, using **RESET** to restart a board or the
**LEVEL** arrows to jump between puzzles.
