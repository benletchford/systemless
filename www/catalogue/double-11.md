---
id: double-11
kind: game
title: Double 1.1
summary: >-
  Classic Macintosh Mah-jongg-inspired tile-matching puzzle game by Daniel Dorval
  (PCV Enr.) featuring educational mathematics and visual assimilation themes,
  multiple board layouts, and a built-in theme editor.
developer: Daniel Dorval
publisher: PCV Enr.
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: d4e09418c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Double 1.1 BinHex archive on
      Classic 68K at 800x600. Dismisses the PCV splash screen and Help window, opens File
      -> New (Cmd+N), starts the Additions Demo (Easy) Mah-jongg board, dismisses the
      Additions rules dialog, selects the top-left brown 8 tile (highlighting it in
      orange), and clicks the matching bottom-left brown 8 tile to remove the pair over
      658 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7838
runtime:
  executable_path: Double (FAT) /Double (FAT)
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4acb00cc450bc1d3b180d7a1680e773ce740ae5220ac3fcb679a130a64abbb39
    size_bytes: 1438525
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/double-11.hqx
    - https://github.com/benletchford/systemless/issues/7838
    license: Shareware
    rights_holder: Daniel Dorval / PCV Enr.
    permission: >-
      Author-submitted Info-Mac demonstration shareware distribution by Daniel Dorval
      (double@pcv-soft.com, PCV Enr.) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded archive containing Double (FAT) 1.1 (1,438,525 bytes,
      SHA-256 4acb00cc450bc1d3b180d7a1680e773ce740ae5220ac3fcb679a130a64abbb39).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8889ad5275de87986ad07dd22817e97710a9052aed8c3f484df2132e189e1ef9
    size_bytes: 18903
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7838
    rights_holder: Daniel Dorval / PCV Enr.
    permission: >-
      Fresh Systemless capture from the freely redistributable Double 1.1 Macintosh
      Info-Mac shareware demonstration distribution.
    notes: >-
      419-by-313 content-only Classic 68K gameplay capture showing the Additions Demo
      (Easy) Mah-jongg board after matching and removing a pair of brown 8 tiles, with
      no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/double-11.hqx
- https://github.com/benletchford/systemless/issues/7838
---

Double 1.1 is a classic Macintosh Mah-jongg-inspired tile-matching puzzle game
by Daniel Dorval (PCV Enr.) featuring educational mathematics and visual
assimilation themes, multiple tile layouts, and a built-in theme editor.

![Double 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/88/8889ad5275de87986ad07dd22817e97710a9052aed8c3f484df2132e189e1ef9.png)
