---
id: blox-arcade
kind: game
title: Blox Arcade 1.0.2
summary: >-
  Classic Macintosh 68K and PowerPC shareware falling-block puzzle game by Danny
  Espinoza featuring four Tetris-style modes, 256-color custom backgrounds and
  tiles, and game save/restore.
developer: Danny Espinoza
publisher: Danny Espinoza
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: f8eea4535
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Blox Arcade 1.0.2
      BinHex/StuffIt archive (Blox Arcade ƒ/Blox Arcade 1.0.2) on PowerPC at 640x480. Dismisses the
      shareware notice via Not Yet, starts Blox Classic from the File menu, moves and
      drops multiple tetrominoes with arrow keys and Space, and advances Score from 0 to
      40 with next-piece preview and Level HUD intact across 1,042 frontend ticks
      (1,006 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7481
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: f8eea4535
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Blox Arcade 1.0.2
      BinHex/StuffIt archive (Blox Arcade ƒ/Blox Arcade 1.0.2) on Classic 68K at 640x480. Dismisses
      the shareware notice via Not Yet, starts Blox Classic from the File menu, moves
      and drops multiple tetrominoes with arrow keys and Space, and advances Score from
      0 to 40 with next-piece preview and Level HUD intact across 1,042 frontend ticks
      (1,604 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7481
runtime:
  executable_path: Blox Arcade ƒ/Blox Arcade 1.0.2
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 3b08cdeb37afd194a347577715e4d0d88b2e67b93f6bde716b9641cbb870ce9f
    size_bytes: 519812
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/blox-arcade-102.hqx
    - https://github.com/benletchford/systemless/issues/7481
    license: Shareware
    rights_holder: Danny Espinoza
    permission: "Author-submitted shareware in the original Info-Mac distribution (blox-arcade-102.hqx, From: SadDino@aol.com, Subject: Blox Arcade 1.0.2) with explicit trial/copying permission in the application dialog."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the FAT 68K/PowerPC Blox
      Arcade 1.0.2 application, backgrounds, music, and high scores (519,812 bytes,
      SHA-256 3b08cdeb37afd194a347577715e4d0d88b2e67b93f6bde716b9641cbb870ce9f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e143ac73b9bf07d3a0d270c033a3b41b7997e9f4e0f113d48583e1ae2d721232
    size_bytes: 3914
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7481
    rights_holder: Danny Espinoza
    permission: >-
      Fresh Systemless capture from the freely redistributable Blox Arcade 1.0.2
      Macintosh shareware application.
    notes: >-
      288-by-381 content-only gameplay capture of Blox Classic showing stacked and
      falling 256-color tetrominoes, next-piece preview, Level 1, and Score 40 with no
      Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/blox-arcade-102.hqx
- https://github.com/benletchford/systemless/issues/7481
---

![Blox Arcade 1.0.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/e1/e143ac73b9bf07d3a0d270c033a3b41b7997e9f4e0f113d48583e1ae2d721232.png)

Play **Blox Arcade 1.0.2** (1995), **Danny Espinoza's** classic Macintosh 68K
and PowerPC shareware falling-block puzzle game. Choose from four games in one
application — a classic Tetris mode plus three original variations — with
256-color tiles, custom backgrounds, and save/restore support.

## Controls

- **Left / Right Arrow** — Move falling piece
- **Up Arrow** — Rotate piece
- **Space** — Drop piece
- **`File -> New Game`** (after clicking **Not Yet** on the shareware dialog) — Start a new game
