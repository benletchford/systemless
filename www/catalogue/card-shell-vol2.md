---
id: card-shell-vol2
kind: game
title: Card Shell Volume 2
summary: >-
  Classic 1993 Macintosh 68K solitaire card game collection by Ralph S.
  Sutherland (The Smith, The Prince, and The Towers), featuring 256-colour card graphics, 40
  deck designs, 60 background patterns, and full undo/redo.
developer: Ralph S. Sutherland
publisher: Info-Mac Archive
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1b8a0de7f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged card-shell-vol2-101.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Launches The Smith (default
      executable of the three-game collection), renders the 256-colour solitaire tableau
      with eight foundations and eight columns, and deals a new row of eight cards from
      the stock pile via mouse click across 185 frontend ticks (785 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8234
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
    sha256: 985f7e0a3db51bda922bcbe1ad0242ac2469e6a7974b29fd02997f6c9f76e562
    size_bytes: 313009
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/card-shell-vol2-101.hqx
    - https://github.com/benletchford/systemless/issues/8234
    license: Freeware
    rights_holder: Ralph S. Sutherland
    permission: >-
      Author-submitted freeware uploaded directly by Ralph S. Sutherland
      (ralph@zwicky.Colorado.EDU) to the Info-Mac Archive on 25 August 1993 for public
      redistribution.
    notes: >-
      Original BinHex-encoded archive card-shell-vol2-101.hqx (313,009 bytes, SHA-256
      985f7e0a3db51bda922bcbe1ad0242ac2469e6a7974b29fd02997f6c9f76e562) containing
      Card Shell Volume 2 v1.0.1 (The Smith, The Prince, and The Towers) for Classic 68K
      Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2d4bcfd4eb7f93ad6a8f39e2ddaca537fcd9ba6c5856ee2ca39518a242c7f8ff
    size_bytes: 9809
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8234
    license: Freeware
    rights_holder: Ralph S. Sutherland
    permission: >-
      Fresh Systemless capture from the freely redistributable Card Shell Volume 2
      v1.0.1 Info-Mac archive distribution.
    notes: >-
      532-by-478 Classic 68K gameplay capture showing The Smith solitaire tableau
      with 256-colour cards.
---

**Card Shell Volume 2** (v1.0.1) is a 1993 Classic 68K Macintosh solitaire
collection written by Ralph S. Sutherland, bundling three full-colour card games
(**The Smith**, **The Prince**, and **The Towers**) built on the same
256-colour card framework as Card Shell Volume 1.

![Card Shell Volume 2 gameplay](https://assets.systemless.org/catalogue/media/sha256/2d/2d4bcfd4eb7f93ad6a8f39e2ddaca537fcd9ba6c5856ee2ca39518a242c7f8ff.png)

Click the stock pile to deal across the eight tableau columns, build ascending
foundations across the top row, and customise the table with 40 card-back
designs, 60 background patterns, and full undo/redo.
