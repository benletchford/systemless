---
id: pattris
kind: game
title: Pattris++ 1.01
summary: >-
  Classic 68K Macintosh color falling-block puzzle game by Marcello Valeri
  featuring patterned tetrominoes, a next-piece preview box, and level
  progression.
developer: Marcello Valeri
publisher: Marcello Valeri
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: caecc8bb9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pattris++ 1.01 BinHex
      archive (pattris Folder/Pattris++ 1.01 (unreg.)) on 68K. Dismisses the
      shareware notice dialog with Return and verifies active falling-block
      gameplay, piece landing and locking at the bottom of the well, spawning
      of the next tetromino, and updating of the NEXT preview box and
      LINES/SCORE/LEVEL HUD across 2,470 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8731
runtime:
  executable_path: pattris Folder/Pattris++ 1.01 (unreg.)
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/pattris.hqx
    expected_sha256: c1e761fff1faeed0d629efbfc5a4d9df4f5128ff341e65a279cdf464772d47ec
    expected_size: 99031
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/pattris.hqx
    - https://github.com/benletchford/systemless/issues/8731
    license: Shareware
    rights_holder: Marcello Valeri
    permission: >-
      Freely redistributable classic Macintosh shareware game by Marcello
      Valeri, submitted to the Info-Mac archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing pattris Folder/Pattris++ 1.01 (unreg.)
      (99,031 bytes, SHA-256
      c1e761fff1faeed0d629efbfc5a4d9df4f5128ff341e65a279cdf464772d47ec).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pattris/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8731
    rights_holder: Marcello Valeri
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Pattris++ 1.01 classic Macintosh application.
    notes: >-
      Content-only gameplay capture of Pattris++ 1.01 on 68K showing a landed
      patterned I-piece, an actively falling purple L-piece, the NEXT preview
      box, and the LINES/SCORE/LEVEL HUD, with no Classic Mac menu bar or host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/pattris.hqx
- https://github.com/benletchford/systemless/issues/8731
---

![Pattris++ 1.01 gameplay](incoming/pattris/screenshot.png)

Stack patterned falling blocks and clear lines in **Pattris++ 1.01**,
**Marcello Valeri**'s classic 68K Macintosh color Tetris-style puzzle game.
Watch the **NEXT** preview box, position each tetromino as it drops, and
build up your score as the level climbs.

## Getting Started

- Press **Return** (or click **OK**) to dismiss the shareware notice dialog and
  begin playing immediately.
- Use the keyboard controls to move and rotate falling pieces and clear
  completed horizontal lines.
