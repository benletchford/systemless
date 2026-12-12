---
id: pac-the-man
kind: game
title: Pac the Man
summary: >-
  Navigate neon mazes, eat dots and power pellets, and dodge ghosts in Sebastian
  Wegner's classic fat-binary Macintosh freeware arcade game.
developer: Sebastian Wegner
publisher: Sebastian Wegner
year: 1996
architectures:
- 68k
- ppc
default_architecture: ppc
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 8e00fa423
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Pac the Man 4.5.1 Freeware
      StuffIt archive on PowerPC at 640x480 and 8-bit colour depth. Launches cleanly into
      the language selection dialog; clicking English opens the title and high-scores
      screen; File -> New Game starts Level 1. Steering with the arrow keys (Left, Up,
      Right) navigates the maze, eats dots, animates ghosts and increases Score from 5 to
      45 with zero budget-exhausted frames across 618 frontend ticks (588 guest
      ticks). Browser qualification, sustained play, high-score persistence and audio
      fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7301
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 8e00fa423
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pac the Man 4.5.1 Freeware
      StuffIt archive on 68K at 640x480 and 8-bit colour depth. Launches cleanly into the
      language selection dialog; clicking English opens the title and high-scores
      screen; File -> New Game starts Level 1. Steering with the arrow keys (Left, Up, Right)
      navigates the maze, eats dots, animates ghosts and increases Score to 50 with
      zero budget-exhausted frames across 618 frontend ticks (1,186 guest ticks). Browser
      qualification, sustained play, high-score persistence and audio fidelity remain
      unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7301
runtime:
  executable_path: PactheMan 4.5.1 Freeware/PactheMan4.5.1/Pac the Man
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
    sha256: c9d9f0de70f29bbb267145d7a4f0264ee214365e79a8c336600243604fb14c82
    size_bytes: 584107
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/p/
    - https://www.vintageapplemac.com/files/games/PactheMan%204.5.1%20Freeware.sit
    - https://github.com/benletchford/systemless/issues/7301
    license: Pac the Man 4.5.1 Freeware
    rights_holder: Sebastian Wegner
    permission: >-
      Released by Sebastian Wegner (McSebi) as freeware in the original PactheMan
      4.5.1 Freeware distribution archive.
    notes: >-
      Complete original Pac the Man 4.5.1 Freeware StuffIt archive (584,107 bytes,
      SHA-256 c9d9f0de70f29bbb267145d7a4f0264ee214365e79a8c336600243604fb14c82), served
      without alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d8bb72ff15e0dd972264eb62b003917acbf464080c3c1c5969c679507e030b64
    size_bytes: 31067
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7301
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 640-by-480 deterministic native PowerPC 8-bit guest framebuffer to
      the 634-by-410 gameplay content surface during Level 1, excluding surrounding
      black padding without altering game pixels.
references:
- https://www.vintageapplemac.com/software/games/p/
- https://github.com/benletchford/systemless/issues/7301
---

![Pac the Man gameplay](https://assets.systemless.org/catalogue/media/sha256/d8/d8bb72ff15e0dd972264eb62b003917acbf464080c3c1c5969c679507e030b64.png)

Navigate neon mazes, eat dots and power pellets, and dodge ghosts in **Pac the
Man 4.5.1**, **Sebastian Wegner's** classic fat-binary Macintosh freeware arcade
game.

Choose your language (**English**, **Deutsch**, **Español**, or **Français**) on
startup, then select **File -> New Game** to begin Level 1. Steer with the
**Arrow keys**, pause with **Space**, and abort a run with **Esc**.

This entry uses the complete, unmodified **Pac the Man 4.5.1 Freeware** StuffIt
archive. Bounded native PowerPC and 68K testing covers startup, language
selection, starting a new game, maze navigation, dot collection and score
progression. Browser launch remains disabled pending browser qualification.
