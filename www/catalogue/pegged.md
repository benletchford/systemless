---
id: pegged
kind: game
title: Pegged 2.13
summary: >-
  Classic 68K Macintosh shareware peg solitaire puzzle game by Cary Torkelson
  featuring multiple board layouts, built-in puzzles, undo, and a custom board editor.
developer: Cary Torkelson
publisher: Cary Torkelson
year: 1993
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
    systemless_version: 5624aa224
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pegged 2.13.sit archive (Pegged
      2.13/Pegged 2.13) on 68K at 8-bit color depth. Boots cleanly to the Pegged board
      window with toolbar controls and the initial 6-peg cross puzzle, drags the
      center peg upward over the top peg to complete a valid jump (reducing pegs from 6 to 5
      and triggering the move sound), and opens About Pegged from the Apple menu
      across 165 frontend ticks (722 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7963
runtime:
  executable_path: Pegged 2.13/Pegged 2.13
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: c08b605c5ae28630abaa9587b2c12c18e4b42f08f863cdb029caf50e7bf600ad
    size_bytes: 71445
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/p/
    - https://www.vintageapplemac.com/files/games/Pegged%202.13.sit
    - https://github.com/benletchford/systemless/issues/7963
    license: Shareware
    rights_holder: Cary Torkelson
    permission: "Original shareware distribution by Cary Torkelson. The in-application About Pegged dialog explicitly states: \"This is a shareware program. Unaltered copies of it may be freely distributed.\""
    notes: >-
      Original StuffIt archive containing Pegged 2.13/Pegged 2.13 (68K application)
      and bundled documentation (71,445 bytes, SHA-256
      c08b605c5ae28630abaa9587b2c12c18e4b42f08f863cdb029caf50e7bf600ad).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7537739d4375339afe5ef13ec6069c011e75f9947b2e140704cf1495bad23421
    size_bytes: 1254
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7963
    rights_holder: Cary Torkelson
    permission: >-
      Fresh Systemless capture from the freely redistributable Pegged 2.13 Macintosh
      shareware distribution.
    notes: >-
      189-by-205 content-only 68K 8-bit gameplay capture showing the Pegged board and
      toolbar after jumping the center peg over the top peg (5 pegs remaining),
      excluding the Classic Mac window chrome, menu bar, and desktop framing.
references:
- https://www.vintageapplemac.com/software/games/p/
- https://www.vintageapplemac.com/files/games/Pegged%202.13.sit
- https://github.com/benletchford/systemless/issues/7963
---

Pegged 2.13 is a Classic 68K Macintosh shareware peg solitaire game by Cary
Torkelson. Jump pegs horizontally or vertically over adjacent pegs to remove them
from the board, choose from built-in boards and puzzles, or design your own in
the custom editor.

![Pegged 2.13 gameplay](https://assets.systemless.org/catalogue/media/sha256/75/7537739d4375339afe5ef13ec6069c011e75f9947b2e140704cf1495bad23421.png)

Drag any peg over an adjacent peg into an empty hole to make a jump, and use the
**Board**, **Puzzle**, and **Custom** menus or the top toolbar to switch layouts
and undo moves.
