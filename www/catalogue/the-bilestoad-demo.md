---
id: the-bilestoad-demo
kind: game
title: The Bilestoad Demo
summary: >-
  Classic 256-color Macintosh remake of Marc Goodman's 1982 Apple II strategic
  arcade hand-to-hand combat game. Duel opponents across island arenas with axes,
  scythes, and shields while tracking the battle on three tactical minimaps.
developer: Marc Goodman
publisher: Marc Goodman
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
aliases:
- /bilestoad-09e-demo
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 57e62a653
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Bilestoad pre-release demo
      v0.9e BinHex archive (Bilestoad Pre-demo/Bilestoad v0.9e) on PowerPC in 8-bit color.
      Advances through the Welcome, player registration, and level objective dialogs
      into active island arena hand-to-hand combat with skeleton and Meatling fighters,
      axe/scythe combat, and three tactical minimaps, responding to keyboard input
      across 556 frontend ticks (556 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7519
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 9b3e42372
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Bilestoad 0.9e Demo
      BinHex archive (Bilestoad Pre-demo/Bilestoad v0.9e) on PowerPC in 8-bit
      color mode. Boots cleanly to the Welcome dialog, accepts player
      registration and keyboard text input, displays the Level 0 mission
      briefing, and enters the 256-color island arena with animated Meatling
      axe combat and three minimap panels across 1,015 frontend ticks (1,015
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8790
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 9b3e42372
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bilestoad 0.9e Demo
      BinHex archive (Bilestoad Pre-demo/Bilestoad v0.9e) on Classic 68K.
      Boots cleanly through the Welcome, player registration, and Level 0
      mission briefing dialogs into the 256-color island arena with animated
      Meatling axe combat across 1,015 frontend ticks (1,615 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8790
runtime:
  executable_path: Bilestoad Pre-demo/Bilestoad v0.9e
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e
    size_bytes: 3393293
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    - https://github.com/benletchford/systemless/issues/7519
    - https://github.com/benletchford/systemless/issues/8790
    license: Demo
    rights_holder: Marc Goodman
    permission: Freely redistributable pre-release demo submitted directly to the Info-Mac Stanford
      archives by the original author Marc Goodman.
    notes: Original BinHex archive containing Bilestoad Pre-demo/Bilestoad v0.9e (3,393,293 bytes,
      SHA-256 309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 352c6b9c3c2358be99ae4496d67446159f200a27d33d0b61366efe4f41f499d3
    size_bytes: 158458
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7519
    rights_holder: Marc Goodman
    permission: >-
      Fresh Systemless capture from the freely redistributable The Bilestoad
      pre-release demo v0.9e Macintosh application.
    notes: >-
      800-by-580 content-only gameplay capture of The Bilestoad Demo (v0.9e) on
      PowerPC showing a skeleton fighter with a scythe engaging a Meatling opponent with an
      axe in the island arena alongside the three tactical minimaps, with no Classic
      Mac menu bar, window title bar, or host UI.
- id: capture-bilestoad-09e-demo
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-bilestoad-demo/bilestoad-09e-demo.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8790
    rights_holder: Marc Goodman
    permission: Fresh Systemless capture from the freely redistributable pre-release demo of The
      Bilestoad 0.9e classic Macintosh application.
    notes: Content-only 800x580 gameplay capture of The Bilestoad 0.9e Demo on PowerPC (8-bit
      color) showing two Meatlings dueling with axes on the island arena alongside the three minimap
      panels, with no Classic Mac menu bar or letterbox border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
- https://github.com/benletchford/systemless/issues/7519
- https://github.com/benletchford/systemless/issues/8790
---

![The Bilestoad Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/35/352c6b9c3c2358be99ae4496d67446159f200a27d33d0b61366efe4f41f499d3.png)

Play **The Bilestoad Demo** (v0.9e, 1995), **Marc Goodman**'s modernized
256-color Macintosh remake of his cult-classic 1982 Apple II strategic arcade
hand-to-hand combat game. Register one or two players (or watch `City Control`
AI fighters duel) and battle across island arenas with axes, scythes, and
shields while tracking both combatants on three tactical minimaps.

## Getting Started

- Press **Return** on the Welcome dialog to open player registration.
- Type a player name for **Player 1** (leave `City Control` for AI control) and
  press **Return**, then press **Return** on the level objective dialog to enter
  the arena.
- Use the **Game** menu to start a new match or configure options.
