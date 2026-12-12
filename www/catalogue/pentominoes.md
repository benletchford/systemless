---
id: pentominoes
kind: game
title: Pentominoes 2.0
summary: >-
  Classic Macintosh 68K puzzle game by Mark Pilgrim where you rotate, flip, and
  place twelve 3D-shaded pentomino pieces across more than 90 boards without overlap.
developer: Mark Pilgrim
publisher: Merrimac Software Group
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: c95636c18
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pentominoes 2.0 BinHex/StuffIt
      archive (Pentominoes 2.0 ƒ/Pentominoes) on 68K at 800x600. Dismisses the
      first-run personalization dialog, closes the Help window, opens an 8 x 8 board via File
      -> New, highlights five squares in row 1 to place the red I-pentomino, and
      highlights a five-square plus shape to place the cyan X-pentomino (both palette buttons
      grey out) across 365 frontend ticks (932 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7402
runtime:
  executable_path: Pentominoes 2.0 ƒ/Pentominoes
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: ee5a936711aee1f420a0c93258a625d30df584e8d2be2d78e5c91070f94b9fd9
    size_bytes: 211806
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pentominoes-20.hqx
    - https://github.com/benletchford/systemless/issues/7402
    license: GNU General Public License
    rights_holder: Mark Pilgrim
    permission: >-
      Released under the GNU General Public License (bundled GNU General Public
      License file, 17,982 bytes) in the original unmodified Info-Mac distribution archive
      (pentominoes-20.hqx).
    notes: >-
      Original BinHex-encoded StuffIt archive containing Pentominoes, Pentominoes
      boards, and the GNU General Public License (211,806 bytes, SHA-256
      ee5a936711aee1f420a0c93258a625d30df584e8d2be2d78e5c91070f94b9fd9).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1542badcadb9665cc29e09339d0f7108f21ff59a38df1d5ccfaea8d213f0e351
    size_bytes: 3848
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7402
    rights_holder: Mark Pilgrim
    permission: >-
      Fresh Systemless capture from the GPL-licensed Pentominoes 2.0 Macintosh
      application.
    notes: >-
      295-by-295 content-only 68K gameplay capture showing the 8 x 8 board with the
      red I-pentomino and cyan X-pentomino placed, excluding window title bars, borders,
      Classic Mac menu bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pentominoes-20.hqx
- https://github.com/benletchford/systemless/issues/7402
---

![Pentominoes 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/15/1542badcadb9665cc29e09339d0f7108f21ff59a38df1d5ccfaea8d213f0e351.png)

Play **Pentominoes 2.0** (1995), **Mark Pilgrim's** classic Macintosh 68K
piece-placing puzzle game featuring 3D-shaded tiles, a built-in board editor, and
over 90 puzzle boards.

## Controls

- **File → New** — Start a new puzzle board
- **Click squares on the board** — Highlight five connected squares in the shape of a pentomino
- **Click a piece in the top palette** — Place that pentomino onto the highlighted squares
- **Board menu** — Choose from over 90 included puzzle boards
