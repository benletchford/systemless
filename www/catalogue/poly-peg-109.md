---
id: poly-peg-109
kind: game
title: Poly-Peg 1.09
summary: >-
  Classic 1997 Macintosh 68K peg solitaire board game featuring 21 hexagonal,
  triangular, cross, and rectangular boards with 3D-shaded marbles and live peg and
  move counters.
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
    systemless_version: 1ccef1199
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Poly-Peg 1.09 BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots to the 21-board selector, opens the
      classic English cross board (32 pegs, 4 possible moves), and executes three
      click-to-jump moves reducing pegs from 32 to 29 with accurate board updates and
      possible-move count (5) across 288 frontend ticks (888 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8082
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 98c94d4cebdef1197d504c81449daa9c3f46ec61063fbe2f9b7a6dce4ec8170a
    size_bytes: 244218
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-peg-109.hqx
    - https://github.com/benletchford/systemless/issues/8082
    license: Freeware
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Freely redistributable Info-Mac Archive submission by author STH@ecl.psu.edu
      (June 1997).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the 68K Poly-Peg 1.09
      application (244,218 bytes, SHA-256
      98c94d4cebdef1197d504c81449daa9c3f46ec61063fbe2f9b7a6dce4ec8170a).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 647d0aa44ac46ee46ea3fddf46a2e81fe720c912e495e7304493c53279bb78c3
    size_bytes: 85689
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8082
    rights_holder: STH@ecl.psu.edu
    permission: >-
      Fresh Systemless capture from the freely redistributable Poly-Peg 1.09
      distribution.
---

**Poly-Peg 1.09** is a 1997 classic Macintosh 68K peg solitaire board game on
hexagonal and square grids, offering 21 built-in board layouts plus a custom
board editor.

Select any board from the opening grid, click a peg to select it, and click an
empty hole two spaces away to jump and remove the intervening peg. The goal is
to clear the board down to a single remaining peg.

![Poly-Peg 1.09 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/64/647d0aa44ac46ee46ea3fddf46a2e81fe720c912e495e7304493c53279bb78c3.png)
