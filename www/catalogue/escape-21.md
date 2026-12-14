---
id: escape-21
kind: game
title: Escape! 2.1
summary: >-
  Classic Macintosh Daleks-inspired strategy arcade game by John V. Holder where
  you navigate mazes to collect gems, weapons, and mines while outsmarting
  relentless pursuing robots.
developer: John V. Holder
publisher: Info-Mac
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 9f81f4c8c
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Escape! 2.1 BinHex archive
      (escape-21.hqx) on PowerPC. Dismisses the 256-color depth notice and shareware
      dialog, renders Level 1 with grid, gems, red robots, player, and HUD, and processes
      turn-based mouse movement and robot pursuit across 290 frontend ticks (290 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7633
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 9f81f4c8c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Escape! 2.1 BinHex archive
      (escape-21.hqx) on Classic 68K. Dismisses the shareware dialog, renders Level 1
      cleanly, and processes movement and robot collision across 192 frontend ticks (783
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7633
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e2dd8ec149a8a099edb762b21e6205348553fd0dcc7dea160d4dcdd507691224
    size_bytes: 334564
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/escape-21.hqx
    - https://github.com/benletchford/systemless/issues/7633
    license: Shareware
    rights_holder: John V. Holder
    permission: >-
      Shareware submitted directly by the author John V. Holder
      (jvholder@northcoast.com) to the public Info-Mac archive (/info-mac/game/arc/escape-21.hqx) as $10
      shareware.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Escape! 2.1 fat binary
      (Classic 68K and PowerPC native) and documentation (334,564 bytes, SHA-256
      e2dd8ec149a8a099edb762b21e6205348553fd0dcc7dea160d4dcdd507691224).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f13143cb5be5a5f8aa65cd8928af4ae34f57e5d89704dca6f91fa83a4e07f9f4
    size_bytes: 2404
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7633
    rights_holder: John V. Holder
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Escape! 2.1
      Macintosh distribution.
    notes: >-
      495-by-282 content-only PowerPC gameplay capture showing Escape! 2.1 Level 1
      with the grid, player, pursuing red robots, collectible gems, and status HUD,
      excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/escape-21.hqx
- https://github.com/benletchford/systemless/issues/7633
---

![Escape! 2.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/f1/f13143cb5be5a5f8aa65cd8928af4ae34f57e5d89704dca6f91fa83a4e07f9f4.png)

Escape! 2.1 is a classic Macintosh strategy arcade game by John V. Holder
inspired by Daleks. Move across the grid to collect gems, mines, and sizzle
bombs while luring relentless pursuing robots into collisions and hazards.
