---
id: allostris-20
kind: game
title: "Allostris 2.0"
summary: >-
  Classic Macintosh PowerPC falling-block puzzle game by Frithjof Kohl
  featuring customizable figure sets, configurable board dimensions, and
  multiple classic and custom block modes.
developer: Frithjof Kohl
publisher: Frithjof Kohl
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "Allostris 2.0 release/Allostris 2.0"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: e1c69f15a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged allostris-20.hqx
      archive on PowerPC (Allostris 2.0 release/Allostris 2.0). Dismisses the
      shareware registration dialog with Escape, opens File -> Open Figure
      Set... -> games/4 Blocks, starts gameplay via Options -> Play, drops two
      pieces onto the 10x15 grid, and advances piece count to 2 and score to 92
      across 852 frontend ticks (770 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9074
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/allostris-20.hqx
    expected_sha256: f1f43acaa2722941d041a2b5a0553537ba2042659ea63c56cb49d707d359a55c
    expected_size: 2010374
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/allostris-20.hqx
    - https://github.com/benletchford/systemless/issues/9074
    license: Shareware (Frithjof Kohl / Info-Mac)
    rights_holder: Frithjof Kohl
    permission: >-
      Freely redistributable shareware release submitted by the author to the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive allostris-20.hqx (2,010,374 bytes,
      SHA-256 f1f43acaa2722941d041a2b5a0553537ba2042659ea63c56cb49d707d359a55c),
      containing Allostris 2.0 release/Allostris 2.0 and bundled figure sets.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/allostris-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9074
    license: Shareware (Frithjof Kohl / Info-Mac)
    rights_holder: Frithjof Kohl
    permission: >-
      Captured from the unchanged allostris-20.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 524x540 gameplay screenshot of Allostris 2.0 playing the
      bundled "4 Blocks" figure set on a 10x15 board with score 92 and active
      falling piece.
---

**Allostris 2.0** is a 1999 Classic Macintosh PowerPC falling-block puzzle game
by Frithjof Kohl (with penguin artwork by Eva Kohl), expanding on classic
Tetris with customizable figure sets and board dimensions.

Players can load bundled figure sets (such as *4 Blocks*, *Balloon*, *Blobs*,
and *Block & Ring*) or design their own custom block shapes, adjust the field
size, and track high scores per figure set.

![Allostris 2.0 gameplay](incoming/allostris-20/screenshot.png)
