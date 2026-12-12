---
id: slithereens
kind: game
title: Slithereens
summary: Guide Luther the snake through mazes, gobbling rival snakes and power-ups.
developer: Jesse Liesch
publisher: Ambrosia Software
year: 1998
architectures:
- ppc
default_architecture: ppc
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-11"
    tester: Catalogue maintainer
    systemless_version: a42359a65
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Slithereens 1.0 StuffIt
      installer archive. Choosing Let it be at the resolution prompt advances through the
      Ambrosia splash and title loading screen to the main menu. Clicking New 1-Player Game
      enters Level 1 at 640x480; arrow-key input steers Luther while rival snakes move
      and the level timer counts down with zero budget-exhausted frames. Browser
      qualification, full-level completion, two-player mode and audio fidelity remain
      unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7276
runtime:
  executable_path: Slithereens 1.0/Slithereens 1.0.0 ƒ/Slithereens
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 36a6eb0321afc5babc1ada7ee684c1ff5e066376eb76a9ac96d246041fc387bb
    size_bytes: 9561757
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/s/
    - https://www.vintageapplemac.com/files/games/Slithereens%201.0.sit
    - https://github.com/benletchford/systemless/issues/7276
    license: Ambrosia Software nonprofit distribution licence
    rights_holder: Jesse Liesch and Ambrosia Software, Inc.
    permission: >-
      The bundled Slithereens License permits nonprofit distribution without prior
      written notice when the software is unchanged and the complete works are included.
      Distribution for profit requires written permission.
    notes: >-
      Complete original Slithereens 1.0 StuffIt installer archive, served without
      alteration. Retains the game, Register Slithereens, Slithereens License, Ambrosia
      FAQs and media. Original shareware trial notice retained without alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ff977b353ba155176922d9a942c7ecc6dafa3648d2a9c00102045c86b88d2c23
    size_bytes: 85086
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7276
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Exact native PPC verified replay of the unchanged archive during Level 1,
      cropped to the 640-by-480 game-owned playfield with no emulator framing, host UI or
      Classic Mac menu bar.
references:
- https://www.vintageapplemac.com/software/games/s/
---

![Slithereens gameplay](https://assets.systemless.org/catalogue/media/sha256/ff/ff977b353ba155176922d9a942c7ecc6dafa3648d2a9c00102045c86b88d2c23.png)

Guide **Luther** through stone mazes, chomping rival snakes and grabbing
power-ups in this fast-paced arcade classic from **Ambrosia Software**.

Choose **Let it be** at the startup resolution prompt, then select **New
1-Player Game** from the main menu. Use the arrow keys to steer Luther through
the maze.

This is the original **Slithereens 1.0** shareware installer archive,
preserving its bundled licence, registration application and documentation.
Bounded native PowerPC testing covers startup, main menu navigation, entering
Level 1 and arrow-key steering. Browser launch remains disabled pending browser
qualification.
