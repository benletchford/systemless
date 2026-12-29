---
id: explorer-33
kind: game
title: Explorer 3.3
summary: >-
  Classic 68K Macintosh Go (Weiqi) game and game-tree recorder by Martin
  Müller featuring a 19x19 board, move numbering, variation trees, and chess
  clock.
developer: Martin Müller
publisher: Martin Müller
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: a6e68ee63
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Explorer 3.3 BinHex
      archive (Explorer Folder/Explorer 3.3) on 68K. Boots cleanly to the
      19x19 Go board (Board: Untitled-1), control palette, game tree, and
      clock window, accepts alternating stone placements at D16, Q4, and Q16
      with move numbering and live game-tree updates (3 Q16) across 435
      frontend ticks (1,035 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8767
runtime:
  executable_path: Explorer Folder/Explorer 3.3
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/explorer-33.hqx
    expected_sha256: 1b1af9895db4bc4999662926c4bc219158489eab0746a3ed3bc53eaef8037e2f
    expected_size: 418907
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/explorer-33.hqx
    - https://github.com/benletchford/systemless/issues/8767
    license: Shareware
    rights_holder: Martin Müller
    permission: >-
      Freely redistributable classic Macintosh shareware Go game distributed in
      the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Explorer Folder/Explorer 3.3 (418,907
      bytes, SHA-256
      1b1af9895db4bc4999662926c4bc219158489eab0746a3ed3bc53eaef8037e2f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/explorer-33/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8767
    rights_holder: Martin Müller
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Explorer 3.3 classic Macintosh application.
    notes: >-
      Content-only 335x306 gameplay capture of Explorer 3.3 on 68K showing the
      19x19 Go board with alternating black and white stones placed at D16, Q4,
      and Q16 (move 3), with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/explorer-33.hqx
- https://github.com/benletchford/systemless/issues/8767
---

![Explorer 3.3 gameplay](incoming/explorer-33/screenshot.png)

Play and study classic Go (Weiqi) in **Explorer 3.3**, a 68K Macintosh Go
program by **Martin Müller**. Place stones on the 19x19 board, record and
branch game trees, and use the built-in Go engine and game clock.

## Getting Started

- Click any intersection on the **Board: Untitled-1** 19x19 grid to place
  alternating black and white stones.
- Use the **Play** and **Go** menus to configure computer play, board sizes,
  and handicaps, and use the palette on the left to navigate moves and
  variations.
