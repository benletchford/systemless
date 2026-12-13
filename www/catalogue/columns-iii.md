---
id: columns-iii
kind: game
title: Columns III 1.0
summary: >-
  Classic Macintosh 68K and PowerPC shareware falling-gem puzzle game by Ron
  Packard and Greg Whitehead featuring 256-color dragon and treasure-hoard artwork,
  smooth animation, and sound effects.
developer: Ron Packard & Greg Whitehead
publisher: Ron Packard & Greg Whitehead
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
    systemless_version: 675a189d6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns III 1.0 BinHex/StuffIt
      archive (Columns III(PPC).1) on PowerPC. Starts a new game from File -> New,
      renders the 256-color dragon and treasure-hoard playfield, cycles gem order with K,
      drops the column with Space, lands it cleanly at the bottom of the well, and
      spawns the next falling column across 358 frontend ticks (326 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7489
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 675a189d6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Columns III 1.0 BinHex/StuffIt
      archive (Columns III(PPC).1) on Classic 68K. Starts a new game from File -> New,
      plays through falling columns and keyboard input to Game Over and the high-score
      name entry dialog across 358 frontend ticks (924 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7489
runtime:
  executable_path: Columns III(PPC).1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 779461bb629e8b4d4bd8d21ff904b42b82e0e2fb033d42341dcba0646e0582f4
    size_bytes: 256359
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-iii-10.hqx
    - https://github.com/benletchford/systemless/issues/7489
    license: Shareware
    rights_holder: Ron Packard & Greg Whitehead
    permission: "Author-submitted shareware ($8) in the original Info-Mac distribution (columns-iii-10.hqx, From: blaster@best.com, Subject: Columns III v1.0)."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the FAT 68K/PowerPC Columns
      III 1.0 application (256,359 bytes, SHA-256
      779461bb629e8b4d4bd8d21ff904b42b82e0e2fb033d42341dcba0646e0582f4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 32a3d23cb622f532de0ab07a82dc0599bb9f7f11aee696a6ba97c03bccb50cee
    size_bytes: 54363
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7489
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Fresh Systemless capture from the freely redistributable Columns III 1.0
      Macintosh shareware application.
    notes: >-
      452-by-418 content-only gameplay capture of Columns III 1.0 showing the
      256-color dragon and treasure-hoard playfield, falling gem column, landed gems, and
      score display with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-iii-10.hqx
- https://github.com/benletchford/systemless/issues/7489
---

![Columns III 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/32/32a3d23cb622f532de0ab07a82dc0599bb9f7f11aee696a6ba97c03bccb50cee.png)

Play **Columns III 1.0** (1995), **Ron Packard and Greg Whitehead's** classic
Macintosh 68K and PowerPC shareware falling-gem puzzle game. Match three or
more colored gems horizontally, vertically, or diagonally inside the dragon's
treasure-hoard well to rack up combos and high scores.

## Controls

- **`File -> New`** — Start a new game
- **`J` / `L`** — Move falling column left or right
- **`K`** — Cycle gem order within the falling column
- **`Space`** — Drop column
