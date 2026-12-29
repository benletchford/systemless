---
id: space-debris
kind: game
title: Space Debris
summary: >-
  Pilot your ship through starfields, collect every crystal while dodging mines
  and enemies, and escape through the bottom gateway in Richard Bannister's classic
  Macintosh Crystal Quest-style arcade game.
developer: Richard Bannister
publisher: Richard Bannister
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 144d73715
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Space Debris v2.0.sit archive
      (Space Debris v2.0/Space Debris (FAT)) on PowerPC. Launches cleanly through the
      10-second shareware title screen into Level 1 via File -> New Game; mouse steering
      moves the ship and collects crystals (Score increases from 0 to 50, Time counts
      down from 380 to 350) with zero budget-exhausted frames across 870 frontend ticks
      (835 guest ticks). Browser qualification and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7343
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 144d73715
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Space Debris v2.0.sit archive
      (Space Debris v2.0/Space Debris (FAT)) on classic 68K. Launches cleanly through
      the shareware title screen into Level 1 via File -> New Game; mouse steering moves
      the ship and the level timer counts down with zero budget-exhausted frames across
      900 frontend ticks (1,462 guest ticks). Browser qualification and audio fidelity
      remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7343
runtime:
  executable_path: Space Debris v2.0/Space Debris (FAT)
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 4ec9baf932dbdd0f90bfe507bacba2ad9284e9f838baa257ec7a339119c49ae2
    size_bytes: 734135
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/s/
    - https://www.vintageapplemac.com/files/games/Space%20Debris%20v2.0.sit
    - https://github.com/benletchford/systemless/issues/7343
    rights_holder: Richard Bannister
    permission: "Unchanged original Macintosh StuffIt archive of Space Debris v2.0. The bundled Space Debris Docs explicitly permits redistribution: \"Space Debris is published as shareware. It may be freely distributed on media under 2Mb in size (Floppy Disks, etc) and on electronic bulletin boards/the internet provided that you distribute unmodified copies and include this documentation file and the Register application.\""
    notes: >-
      Original StuffIt archive containing Space Debris (FAT) v2.0, Space Debris Docs,
      Register, Software by RFB, and Bookmark Files (734,135 bytes, SHA-256
      4ec9baf932dbdd0f90bfe507bacba2ad9284e9f838baa257ec7a339119c49ae2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b3ce142dd0cc62d9c684cc7d8b0df7bac69b4f6c52c4896a0559c62bd6267fc5
    size_bytes: 3261
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7343
    rights_holder: Richard Bannister
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains Richard Bannister's copyright.
    notes: "Cropped 640-by-480 content-only PowerPC guest playfield captured mid-game on Level 1 after steering with the mouse and collecting a crystal (Score: 50, Lives: 5, Level: 1, Time: 350, Bombs: 1), excluding any Classic Mac menu bar or host UI."
references:
- https://www.vintageapplemac.com/software/games/s/
- https://github.com/benletchford/systemless/issues/7343
---

![Space Debris gameplay](https://assets.systemless.org/catalogue/media/sha256/b3/b3ce142dd0cc62d9c684cc7d8b0df7bac69b4f6c52c4896a0559c62bd6267fc5.png)

Collect every crystal while dodging mines and waves of alien enemies in
**Space Debris** (v2.0, 1997), Richard Bannister's 256-color Macintosh arcade
homage to *Crystal Quest*. Once all crystals on a stage are gathered, the exit
gateway opens at the bottom of the screen so you can advance to the next level.

Wait through the brief unregistered shareware title screen, then choose
**File -> New Game** to start.

## Controls

- **Mouse movement** — Steer your ship
- **Mouse click** — Fire weapon
- **Command** — Detonate a smartbomb
- **Caps Lock** — Pause game
- **Q** — Abort current game
