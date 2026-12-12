---
id: peg-solitaire
kind: game
title: Peg Solitaire 1.11
summary: >-
  Classic Macintosh PowerPC peg solitaire board game by Mark Pazolli where you
  jump purple pegs across a wooden board to clear every peg except one.
developer: Mark Pazolli
publisher: Mark Pazolli Software
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: e4124a91a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Peg Solitaire 1.11 .sit
      archive (Peg Solitaire 1.11/Peg Solitaire 1.11) on PowerPC at 800x600.
      Opens to the 36-peg wooden board with the center hole empty, selects a
      valid peg (highlighting it green), jumps into the center hole decrementing
      Pegs Left from 36 to 35, and performs a second jump decrementing Pegs Left
      to 34 across 270 frontend ticks (270 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7398
runtime:
  executable_path: Peg Solitaire 1.11/Peg Solitaire 1.11
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/Peg%20Solitaire%201.11.sit
    expected_sha256: f36638fbcad51c1e0cc8d5da633db2964f9f06354c46af488c84dba8aa222520
    expected_size: 114305
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/p/
    - https://www.vintageapplemac.com/files/games/Peg%20Solitaire%201.11.sit
    - https://github.com/benletchford/systemless/issues/7398
    rights_holder: Mark Pazolli
    permission: >-
      Unchanged original Macintosh StuffIt archive of Peg Solitaire 1.11 (2000).
      The bundled documentation states under Distribution Information and Legal
      Disclaimer: "You may transmit this product via any medium you desire and
      charge for its distribution appropriately, you must however transmit the
      application and all its associated documents which appear in the version
      which you can download from our site http://cygnus.uwa.edu.au/~pazollin/.
      However you may not alter and redistribute the altered version in any way."
    notes: >-
      Original StuffIt archive containing Peg Solitaire 1.11, Data/Standard
      Interface, and the Documentation folder (114,305 bytes, SHA-256
      f36638fbcad51c1e0cc8d5da633db2964f9f06354c46af488c84dba8aa222520).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/peg-solitaire/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7398
    rights_holder: Mark Pazolli
    permission: >-
      Fresh Systemless capture from the freely redistributable Peg Solitaire 1.11
      Macintosh application.
    notes: >-
      580-by-420 content-only PowerPC gameplay capture showing the wooden board
      after two valid peg jumps with Pegs Left: 34 and Best Score: 10, excluding
      window title bars, borders, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/p/
- https://github.com/benletchford/systemless/issues/7398
---

![Peg Solitaire 1.11 gameplay](incoming/peg-solitaire/gameplay.png)

Play **Peg Solitaire 1.11** (2000), Mark Pazolli's classic Macintosh PowerPC
adaptation of the traditional wooden-board peg solitaire puzzle. Jump pegs
horizontally or vertically over an adjacent peg into an empty hole to remove the
jumped peg, aiming to leave just a single peg on the board.

## Controls

- **Click a peg** — Select a peg to move (highlights green)
- **Click an empty hole** — Jump the selected peg over an adjacent peg into that hole
- **File → New Game** — Reset the board for a new game
