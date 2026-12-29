---
id: jewelbox
kind: game
title: Jewelbox
summary: >-
  Match falling columns of coloured jewels horizontally, vertically or diagonally
  in Rodney & Brenda Jacks' classic 1992 Macintosh shareware puzzle game.
developer: Rodney & Brenda Jacks
publisher: Micro Imagineering
year: 1992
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
    systemless_version: c816aa229
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Jewelbox StuffIt shareware
      archive on 68K at 640x480 and 8-bit colour depth. Launches cleanly into the main
      cabinet window; Game -> Begin starts Level 1 (Lives 3, Rest 50, Score 0). Moving left
      (A), rotating jewels (S), dropping (Space), moving right (D) and dropping a
      second triplet updates the board, advances the Next preview and increases Score to
      150 with zero budget-exhausted frames across 575 frontend ticks (1,142 guest
      ticks). Browser qualification, sustained play, high-score persistence and audio
      fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7295
runtime:
  executable_path: Jewelbox/Jewelbox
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
    sha256: fa9324feb618b2007791f74f8bb28a7110dcc201579266471b6372aa5671e791
    size_bytes: 383109
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/j/
    - https://www.vintageapplemac.com/files/games/Jewelbox.sit
    - https://github.com/benletchford/systemless/issues/7295
    license: Jewelbox shareware distribution notice
    rights_holder: Micro Imagineering
    permission: >-
      The in-game About Jewelbox dialog identifies the game as Shareware ($10 US
      registration to Micro Imagineering) and welcomes unregistered users.
    notes: >-
      Complete original Jewelbox StuffIt archive (383,109 bytes, SHA-256
      fa9324feb618b2007791f74f8bb28a7110dcc201579266471b6372aa5671e791), served without alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4c8aaad70c0d421e753855892734dc5c194f56cc8ca8798251e8d02af1af51bc
    size_bytes: 39297
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7295
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 640-by-480 deterministic native 68K 8-bit guest framebuffer to the
      640-by-460 gameplay content surface during Level 1, excluding the Classic Mac
      menu bar without altering game pixels.
references:
- https://www.vintageapplemac.com/software/games/j/
- https://github.com/benletchford/systemless/issues/7295
---

![Jewelbox gameplay](https://assets.systemless.org/catalogue/media/sha256/4c/4c8aaad70c0d421e753855892734dc5c194f56cc8ca8798251e8d02af1af51bc.png)

Align three or more matching gems horizontally, vertically or diagonally in
**Jewelbox**, **Rodney & Brenda Jacks'** classic 1992 Macintosh shareware
falling-jewels puzzle game from **Micro Imagineering**.

Choose **Game -> Begin** (`⌘B`) to start Level 1. Move falling triplets left or
right with **A** and **D** (or **J** and **L**), rotate the jewels within the
triplet with **S** (or **K**), and drop them immediately with **Space**. An
extended keyboard's numeric keypad (**4**, **5**, **6**, and **0**) is also
supported.

This entry uses the complete, unmodified **Jewelbox** shareware StuffIt archive.
Bounded native 68K testing covers startup, Help and About dialogs, starting a
game, moving, rotating and dropping jewel triplets, and score progression.
Browser launch remains disabled pending browser qualification.
