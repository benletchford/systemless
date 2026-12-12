---
id: scs-snake
kind: game
title: SCS Snake 1.3.1
summary: >-
  Classic Macintosh arcade snake game by Aaron Davidson (Silicon Creek Software)
  with customizable controls, optional block obstacles, and plug-in graphics and
  sound packs.
developer: Aaron Davidson
publisher: Silicon Creek Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 1d3dbbfa4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SCS Snake 1.3.1.sit archive
      (SCS Snake 1.3.1/SCS Snake 1.3.1 [FAT]) on classic 68K at 800x600. Renders the
      splash screen and playfield, supports key rebinding in File -> Options..., starts a
      game via File -> New Game, and steers the snake cleanly down and left across the
      grid with zero budget-exhausted frames across 580 frontend ticks (1,112 guest
      ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7376
runtime:
  executable_path: SCS Snake 1.3.1/SCS Snake 1.3.1 [FAT]
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: acfc33a0433e2a511350ff354a4a57d4e0dd48bb9ac13584d48fcb419399bd24
    size_bytes: 335792
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/s/
    - https://www.vintageapplemac.com/files/games/SCS%20Snake%201.3.1.sit
    - https://github.com/benletchford/systemless/issues/7376
    rights_holder: Aaron Davidson / Silicon Creek Software
    permission: "Unchanged original Macintosh StuffIt archive of SCS Snake 1.3.1. The bundled About SCS Snake 1.3.1 file states: \"SCS Snake may be distributed freely, provided it is not altered in any way, and all of its supporting files are included with it.\""
    notes: >-
      Original StuffIt archive containing SCS Snake 1.3.1 [FAT], About SCS Snake
      1.3.1, Register SCS Snake, and the Snake Optional Files folder (335,792 bytes,
      SHA-256 acfc33a0433e2a511350ff354a4a57d4e0dd48bb9ac13584d48fcb419399bd24).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 396a2c2e563a7c5dea7ead2b597500d849f33ddafe66fa1f44a9d822ccaa4fae
    size_bytes: 948
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7376
    rights_holder: Aaron Davidson / Silicon Creek Software
    permission: >-
      Fresh Systemless capture from the freely redistributable SCS Snake 1.3.1
      Macintosh application.
    notes: >-
      243-by-243 content-only classic 68K gameplay capture showing the bordered grid,
      green snake, and target star, excluding the window title bar, Classic Mac menu
      bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/s/
- https://github.com/benletchford/systemless/issues/7376
---

![SCS Snake 1.3.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/39/396a2c2e563a7c5dea7ead2b597500d849f33ddafe66fa1f44a9d822ccaa4fae.png)

Guide the snake around the grid in **SCS Snake 1.3.1** (1995), Aaron Davidson's
classic Macintosh arcade game from Silicon Creek Software. Collect targets to
grow your score while avoiding the arena walls, your own tail, and optional
block obstacles.

## Controls

- **⌘N** (`File -> New Game`) — Start a new game
- **⌘P** (`File -> Pause`) — Pause or resume
- **⌘O** (`File -> Options...`) — Configure directional keys (defaults: `8` Up, `2` Down, `4` Left, `6` Right; rebindable to arrow keys or any preferred keys)
- **⌘H** (`File -> Show high Scores...`) — View high scores
