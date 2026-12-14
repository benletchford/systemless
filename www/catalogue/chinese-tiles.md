---
id: chinese-tiles
kind: game
title: Chinese Tiles 1.11
summary: >-
  Classic Macintosh PowerPC and 68K Mah-Jongg solitaire tile-matching game by
  Predrag Stanojevic featuring 144-tile layouts, multiple tilesets, move hints,
  undo, and customizable backgrounds.
developer: Predrag Stanojevic
publisher: Predrag Stanojevic
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 56ecf8c5a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Chinese Tiles 1.11 BinHex
      archive (chinese-tiles-111.hqx) on PowerPC. Boots through the shareware
      notice (Not Yet!) to the menu bar, starts a Classic 144-tile layout via
      File -> New game, selects and removes two matching tile pairs (7 of Bamboo
      and 2 of Circles via Special -> Remove tile), reducing the remaining tile
      count from 144 to 140 across 345 frontend ticks (252 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7608
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 56ecf8c5a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chinese Tiles 1.11 BinHex
      archive (chinese-tiles-111.hqx) on Classic 68K. Boots through the shareware
      notice (Not Yet!), starts a Classic 144-tile layout via File -> New game,
      and selects tiles cleanly across 300 frontend ticks (867 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7608
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chinese-tiles-111.hqx
    expected_sha256: 4acbbdf3228bbc9b4439364cd2c0fa6e0f956b8c85fe2374c9fc32b21c77a612
    expected_size: 875930
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chinese-tiles-111.hqx
    - https://github.com/benletchford/systemless/issues/7608
    license: Shareware
    rights_holder: Predrag Stanojevic
    permission: >-
      Author-submitted classic Macintosh shareware explicitly uploaded by Predrag
      Stanojevic (Predrag.B.Stanojevic@telia.se) to the Info-Mac archive for
      public redistribution.
    notes: >-
      Original BinHex-encoded archive containing Chinese Tiles 1.11 (1995-1997)
      fat binary for PowerPC and Classic 68K Macintosh (875,930 bytes, SHA-256
      4acbbdf3228bbc9b4439364cd2c0fa6e0f956b8c85fe2374c9fc32b21c77a612).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chinese-tiles/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7608
    rights_holder: Predrag Stanojevic
    permission: >-
      Fresh Systemless capture from the freely redistributable Chinese Tiles 1.11
      Macintosh shareware distribution.
    notes: >-
      640-by-436 content-only PowerPC gameplay capture showing Chinese Tiles 1.11
      mid-game on the Classic layout after removing two matching tile pairs (140
      tiles remaining), excluding the Classic Mac menu bar, window title bar, and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chinese-tiles-111.hqx
- https://github.com/benletchford/systemless/issues/7608
---

Play **Chinese Tiles 1.11** (1997), **Predrag Stanojevic's** classic Macintosh
Mah-Jongg solitaire game for PowerPC and 68K. Match and clear pairs of free
tiles from a 144-tile stacked layout, with multiple layouts, tilesets, hints,
and undo.

## Getting Started

- Click **Not Yet!** on the opening shareware notice.
- Choose **File -> New game** (`⌘N`) to deal a 144-tile Classic layout.
- Click two matching free tiles to select them, then choose **Special -> Remove
  tile** (`⌘R`) to clear the pair.
- Use **Special -> Find move** (`⌘F`) for a hint or **Special -> Undo move**
  (`⌘U`) to step back.
