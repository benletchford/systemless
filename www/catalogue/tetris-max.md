---
id: tetris-max
kind: game
title: Tetris Max
summary: >-
  Stack falling tetrominoes against Escher-inspired backgrounds and custom music
  in Steve Chamberlin's classic 1996 fat-binary Macintosh shareware puzzle game.
developer: Steve Chamberlin
publisher: Opinicus Microtech
year: 1996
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
    systemless_version: 25d3284c8
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Tetris Max 2.8 StuffIt
      shareware archive on PowerPC at 640x480 and 8-bit colour depth. Launches cleanly into the
      Shareware Notice dialog; clicking Not Yet opens the main cabinet; File -> Begin
      New Game starts Level 1. Moving left (J), rotating (K), dropping (Space), moving
      right (L) and dropping a second piece updates the board, advances the Next
      preview and increases Score to 30 with zero budget-exhausted frames across 641 frontend
      ticks (605 guest ticks). Browser qualification, sustained play, high-score
      persistence and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7299
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 25d3284c8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Tetris Max 2.8 StuffIt
      shareware archive on 68K at 640x480 and 8-bit colour depth. Launches cleanly into the
      Shareware Notice dialog; clicking Not Yet opens the main cabinet; File -> Begin New
      Game starts Level 1. Moving left (J), rotating (K), dropping (Space), moving
      right (L) and dropping a second piece updates the board, advances the Next preview
      and increases Score to 30 with zero budget-exhausted frames across 641 frontend
      ticks (1,203 guest ticks). Browser qualification, sustained play, high-score
      persistence and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7299
runtime:
  executable_path: Tetris Max 2.8/Tetris Max 2.8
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
    sha256: d92106b74e93bca960ccbb613e31f0e95f94290b310de63a22e21756de2c7caa
    size_bytes: 889137
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/t/
    - https://www.vintageapplemac.com/files/games/Tetris%20Max%202.8.sit
    - https://github.com/benletchford/systemless/issues/7299
    license: Tetris Max 2.8 shareware distribution notice
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: >-
      The in-game Shareware Notice dialog identifies Tetris Max 2.8 as $10 shareware
      and permits unregistered evaluation.
    notes: >-
      Complete original Tetris Max 2.8 StuffIt archive (889,137 bytes, SHA-256
      d92106b74e93bca960ccbb613e31f0e95f94290b310de63a22e21756de2c7caa), served without
      alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9197714ea8bf49b617e467eb4cc226d208cbf820e338f4ff8df55d588e4927d0
    size_bytes: 8479
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7299
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 640-by-480 deterministic native PowerPC 8-bit guest framebuffer to
      the 500-by-330 gameplay window content surface during Level 1, excluding the
      Classic Mac menu bar and desktop chrome without altering game pixels.
references:
- https://www.vintageapplemac.com/software/games/t/
- https://github.com/benletchford/systemless/issues/7299
---

![Tetris Max gameplay](https://assets.systemless.org/catalogue/media/sha256/91/9197714ea8bf49b617e467eb4cc226d208cbf820e338f4ff8df55d588e4927d0.png)

Stack falling tetrominoes against Escher-inspired backgrounds and custom music in
**Tetris Max 2.8**, **Steve Chamberlin's** classic 1996 fat-binary Macintosh
shareware puzzle game from **Opinicus Microtech**.

Click **Not Yet** on the shareware notice and choose **File -> Begin New Game** to
start Level 1. Move falling pieces left or right with **J** and **L**, rotate with
**K**, and drop them immediately with **Space**.

This entry uses the complete, unmodified **Tetris Max 2.8** shareware StuffIt
archive. Bounded native PowerPC and 68K testing covers startup, dismissing the
shareware notice, starting a game, moving, rotating and dropping pieces, and score
progression. Browser launch remains disabled pending browser qualification.
