---
id: macintosh-minesweeper
kind: game
title: Macintosh Minesweeper
summary: >-
  Clear a 10x10 minefield using numbered proximity clues in Smith Software
  Insight's classic Macintosh shareware Minesweeper game.
developer: Smith Software Insight
publisher: Smith Software Insight
year: 1996
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Puzzle
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: "5e1156718"
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged MINESWEEPER v3(FAT).sit archive (MineSweeper v3 (FAT)) on classic 68K. Clicking Not Yet dismisses the Smith Software Insight shareware dialog to the Macintosh MINESWEEPER v3 title window; choosing File -> New Game and dismissing the second shareware reminder opens Game Board and Score Board (BOMBS LEFT: 15, BOMBS MARKED: 0); clicking cells flood-fills safe regions, reveals numbered clues (1, 2, 3), and advances TIME to 2 with zero budget-exhausted frames across 396 frontend ticks (966 guest ticks). Browser qualification, sustained play, mine flagging, and audio fidelity remain unverified."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7325
runtime:
  executable_path: MINESWEEPER v3(FAT)/MineSweeper v3 (FAT)
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 8de905e1a34cc4953914081c83441659ad45597e6ccadf79520b4b02a01ce695
    size_bytes: 353756
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/m/
    - https://www.vintageapplemac.com/files/games/MINESWEEPER%20v3(FAT).sit
    - https://github.com/benletchford/systemless/issues/7325
    rights_holder: Smith Software Insight (Shane Smith)
    permission: >-
      Shareware ($5 registration after a 10-day trial). Unregistered evaluation is
      permitted per the in-game Smith Software Insight shareware dialog; this is the
      unchanged original Macintosh StuffIt archive.
    notes: >-
      Original StuffIt archive containing MineSweeper v3 (FAT) (353,756 bytes,
      SHA-256 8de905e1a34cc4953914081c83441659ad45597e6ccadf79520b4b02a01ce695).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 03a678615276c698bfcb8453a3506ac0ec48edd6b240fd7d4e4eb32a62282f84
    size_bytes: 31709
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7325
    rights_holder: Smith Software Insight (Shane Smith)
    permission: >-
      Fresh Systemless capture from the original Macintosh shareware game. The game
      artwork remains Smith Software Insight's copyright.
    notes: "360-by-423 content-only crop of the deterministic classic 68K guest framebuffer captured during active gameplay after revealing tiles on Game Board (BOMBS LEFT: 15, TIME: 2), excluding the Classic Mac menu bar, outer window chrome, and host UI."
references:
- https://www.vintageapplemac.com/software/games/m/
- https://github.com/benletchford/systemless/issues/7325
---

![Macintosh Minesweeper gameplay](https://assets.systemless.org/catalogue/media/sha256/03/03a678615276c698bfcb8453a3506ac0ec48edd6b240fd7d4e4eb32a62282f84.png)

Clear a hidden minefield without triggering a bomb in **Macintosh Minesweeper**
(v3), Shane Smith's classic Macintosh shareware take on *Minesweeper*. Reveal
safe squares to uncover numbered proximity clues, track remaining bombs and
elapsed time on the Score Board, and clear the entire grid.

## Controls

- **Click `Not Yet`** — Dismiss the startup shareware notice
- **File → New Game (`⌘N`)** — Start a new game
- **Click any tile** — Reveal a square and flood-fill adjacent safe cells
