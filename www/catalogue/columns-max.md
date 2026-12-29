---
id: columns-max
kind: game
title: Columns Max
summary: >-
  Align falling trios of coloured gems in rows, columns or diagonals against
  stonework backgrounds and custom music in Steve Chamberlin's classic 1995 fat-binary
  Macintosh shareware puzzle game.
developer: Steve Chamberlin
publisher: Opinicus Microtech
year: 1995
architectures:
- 68k
- ppc
default_architecture: ppc
launch_enabled: true
category: Puzzle
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: f1d6a32ee
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns Max StuffIt shareware
      archive on PowerPC at 640x480 and 8-bit colour depth. Launches cleanly into the
      Shareware Notice dialog; clicking Not Yet opens the main cabinet; File -> Begin New
      Game starts Level 1. Moving left (J), cycling gem order (K), dropping (Space),
      moving right (L) and dropping a second column updates the board, advances the Next
      preview and increases Score from 0 to 75 with zero budget-exhausted frames
      across 495 frontend ticks (454 guest ticks). Browser qualification, sustained play,
      high-score persistence and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7307
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: f1d6a32ee
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Columns Max StuffIt shareware
      archive on 68K at 640x480 and 8-bit colour depth. Launches cleanly into the
      Shareware Notice dialog; clicking Not Yet opens the main cabinet; File -> Begin New
      Game starts Level 1. Moving left (J), cycling gem order (K), dropping (Space),
      moving right (L) and dropping a second column updates the board, advances the Next
      preview and increases Score from 0 to 75 with zero budget-exhausted frames across
      495 frontend ticks (1,052 guest ticks). Browser qualification, sustained play,
      high-score persistence and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7307
runtime:
  executable_path: Columns Max/Columns Max
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: e5889fbd981947018554e4ad770d086aa32c60c92d914553d2fb38c7ae2a485f
    size_bytes: 667276
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/Columns%20Max.sit
    - https://github.com/benletchford/systemless/issues/7307
    license: Columns Max shareware distribution notice
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: >-
      The in-game Shareware Notice and About Columns Max dialogs identify Columns Max
      as $15 shareware and permit unregistered evaluation.
    notes: >-
      Complete original Columns Max StuffIt archive (667,276 bytes, SHA-256
      e5889fbd981947018554e4ad770d086aa32c60c92d914553d2fb38c7ae2a485f), served without
      alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 12a8c4c970368afcebad469dfcb16a06dfe6705633023c5ae30e7390d6448ff8
    size_bytes: 28054
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7307
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 640-by-480 deterministic native PowerPC 8-bit guest framebuffer to
      the 640-by-460 gameplay content surface during Level 1, excluding the Classic Mac
      menu bar with no emulator framing or host UI.
references:
- https://www.vintageapplemac.com/software/games/c/
---

![Columns Max gameplay](https://assets.systemless.org/catalogue/media/sha256/12/12a8c4c970368afcebad469dfcb16a06dfe6705633023c5ae30e7390d6448ff8.png)

Arrange falling columns of three coloured gems to match three or more
horizontally, vertically or diagonally in **Columns Max**, the 1995 Macintosh
shareware puzzle game by **Steve Chamberlin** (**Opinicus Microtech**) and
companion release to **Tetris Max**.

## Controls

- **J / L** — Move column left or right
- **K** — Cycle gem order within the falling column
- **Space** — Drop column
- **File → Begin New Game** — Start a new game
