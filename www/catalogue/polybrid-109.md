---
id: polybrid-109
kind: game
title: Polybrid 1.09
summary: >-
  Classic Macintosh color falling-block puzzle game combining Polytris
  polyominoes with Poly-RC color-matching, where sequences of three or more matching squares
  clear horizontally, vertically, or diagonally.
developer: S. T. Han
publisher: S. T. Han
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 6ea019548
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged polybrid-109.hqx archive on
      Classic 68K at 800x600. Boots cleanly into the fractal-bordered playfield, starts
      gameplay via OK, and responds to numeric keypad controls (4 to move left, 5 to
      rotate) across 384 frontend ticks (984 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8381
runtime:
  executable_path: Polybrid 1.09.cpt/Polybrid Folder/Polybrid 1.09
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 73b0c1928f4b7cf5444a0a16462fa09c8015c65db9805bc52e1d3e3c8a46e346
    size_bytes: 301747
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/polybrid-109.hqx
    - https://github.com/benletchford/systemless/issues/8381
    license: Shareware
    rights_holder: S. T. Han
    permission: "Author-submitted classic Macintosh shareware (From: STH@ecl.psu.edu, ©1994-1996 by S. T. Han) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded Compact Pro archive polybrid-109.hqx (301,747 bytes,
      SHA-256 73b0c1928f4b7cf5444a0a16462fa09c8015c65db9805bc52e1d3e3c8a46e346)
      containing Polybrid 1.09.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 89622879c9022631646b80064d14f41087bfb435eafdfbab0c0da9c89785dd73
    size_bytes: 8014
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8381
    license: Shareware
    rights_holder: S. T. Han
    permission: >-
      Fresh Systemless capture from the freely redistributable Polybrid 1.09 Info-Mac
      distribution.
    notes: >-
      Classic 68K 512x322 content-only gameplay capture of Polybrid 1.09 showing the
      fractal-bordered playfield, falling rotated polyomino, next-piece preview, and
      score counter.
---

![Polybrid 1.09 gameplay](https://assets.systemless.org/catalogue/media/sha256/89/89622879c9022631646b80064d14f41087bfb435eafdfbab0c0da9c89785dd73.png)

**Polybrid 1.09** (1996) is a classic Macintosh color falling-block puzzle game
by **S. T. Han**.

Combining Polytris polyominoes with Poly-RC color matching, Polybrid drops
1-to-4-square colored blocks into the well. Move and rotate falling pieces with
the numeric keypad to align three or more squares of the same color
horizontally, vertically, or diagonally and clear them from the board.
