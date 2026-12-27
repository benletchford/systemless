---
id: columns
kind: game
title: Columns
summary: >-
  Classic 1995 PowerPC and 68K Macintosh falling-gem puzzle game by Ron Packard
  and Greg Whitehead featuring dragon-themed artwork, configurable gem counts, and
  high-score tracking.
developer: Ron Packard & Greg Whitehead
publisher: Ron Packard & Greg Whitehead
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
aliases:
- /columns-ppc
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8e0a9a78e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns 1.0 BinHex archive
      (Columns) on PowerPC at 800x600 in 8-bit color. Boots cleanly to the title and High
      Scores window, starts a game via File -> New Game, renders the dragon playfield
      and falling gem columns, and responds to J/L/K/Space across 630 frontend ticks (607
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7550
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8e0a9a78e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Columns 1.0 BinHex archive
      (Columns) on Classic 68K at 800x600 in 8-bit color. Boots cleanly, starts a game via
      File -> New Game, responds to J/L/K/Space across 630 frontend ticks (1206 guest
      ticks) with zero budget-exhausted frames, and reaches Game Over and the high-score
      name entry dialog cleanly.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7550
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 5c03c3d1e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns PowerPC BinHex archive
      on PowerPC at 800x600. Boots cleanly to the title and High Scores window, starts
      a new game via File -> New Game, responds to J/K/L keyboard controls to move and
      cycle falling gem columns, lands columns in the well, and spawns subsequent
      columns across 356 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7794
runtime:
  executable_path: Columns
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3
    size_bytes: 256283
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7550
    - https://github.com/benletchford/systemless/issues/7794
    license: Shareware
    rights_holder: Ron Packard & Greg Whitehead
    permission: Freely redistributable shareware release of Columns 1.0 submitted directly by
      authors Ron Packard and Greg Whitehead to the Info-Mac archives on 20 May 1995.
    notes: Original BinHex fat-binary archive containing Columns (256,283 bytes, SHA-256 0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9faa95c3e8ce7d0aa943fceb8a94033c0d905f4e33888a7af77518b4399a111d
    size_bytes: 54515
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7550
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Fresh Systemless capture from the freely redistributable Columns 1.0 Macintosh
      application.
    notes: >-
      452-by-418 content-only gameplay capture of Columns 1.0 on PowerPC showing the
      dragon artwork, stacked gems, falling column, and score readout with no menu bar,
      window frame, or host UI.
- id: capture-columns-ppc
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e11eeba61e7ff18a44c3d77b30c9e34756de22d6c5e4a481fdabff854e290362
    size_bytes: 54455
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7794
    rights_holder: Ron Packard & Greg Whitehead
    permission: Fresh Systemless capture from the freely redistributable Columns PowerPC Macintosh
      shareware distribution.
    notes: 454-by-420 content-only PowerPC gameplay capture showing the dragon and treasure hoard
      background, falling and landed jewel columns, live score display, and no Classic Mac menu
      bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
- https://github.com/benletchford/systemless/issues/7550
- https://github.com/benletchford/systemless/issues/7794
---

![Columns gameplay](https://assets.systemless.org/catalogue/media/sha256/9f/9faa95c3e8ce7d0aa943fceb8a94033c0d905f4e33888a7af77518b4399a111d.png)

Play **Columns** (1995), the classic PowerPC and 68K Macintosh falling-gem
puzzle game by **Ron Packard & Greg Whitehead**. Guide falling triplets of
coloured jewels into matching horizontal, vertical, or diagonal rows of three or
more to clear them and rack up high scores.

## Getting Started

- Choose **File → New Game** (or press **⌘N**) to begin playing.
- Use **J** to move left, **L** to move right, **K** to cycle the gems in the
  falling column, and **Space** to drop the column faster.
- Open the **Options** menu to choose 4, 5, or 6 gem types, toggle **Show
  Next**, or adjust sound and rotation direction.
