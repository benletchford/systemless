---
id: polymine-109
kind: game
title: PolyMine 1.09
summary: >-
  Classic Macintosh 68K minesweeper puzzle game with configurable grid shapes,
  obstacles, mine counts, live timer, and score tracking.
developer: STH@ecl.psu.edu
publisher: Info-Mac Archive
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 42139397f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged PolyMine 1.09 BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots to the PolyMine title screen, clicks
      OK to start a new game, reveals safe tiles with adjacency counts, updates the live
      timer and score, and detects mine hits cleanly across 285-315 frontend ticks
      (885-915 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8060
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: da2833e228ff7bf442f22d546da68e2290fa88e6110c13fb1c9aba241a178609
    size_bytes: 205401
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/polymine-109.hqx
    - https://github.com/benletchford/systemless/issues/8060
    license: Freeware
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Freely redistributable Info-Mac Archive submission by author STH@ecl.psu.edu
      (June 1997).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the 68K PolyMine 1.09
      application (205,401 bytes, SHA-256
      da2833e228ff7bf442f22d546da68e2290fa88e6110c13fb1c9aba241a178609).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 22dee6f71d29af837900fa64507f26239835408302592a43cb9593495211f9bd
    size_bytes: 6859
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8060
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Fresh Systemless capture from the freely redistributable PolyMine 1.09
      distribution.
---

**PolyMine 1.09** is a 1997 classic Macintosh 68K minesweeper puzzle game
featuring customizable grid shapes, holes, and mine counts.

Click **OK** to begin, uncover safe cells using the numbered adjacency hints,
and clear the entire board without triggering a mine.

![PolyMine 1.09 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/22/22dee6f71d29af837900fa64507f26239835408302592a43cb9593495211f9bd.png)
