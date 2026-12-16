---
id: mantra-ii
kind: game
title: Mantra II 1.02
summary: >-
  Classic Macintosh freeware action-RPG by The Syzygy Cult following the last
  descendant of Saric across the island of Agrodor.
developer: The Syzygy Cult
publisher: The Syzygy Cult
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 918d5b131
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mantra II v1.02.sit archive
      (Mantra II v1.02/Mantra II v1.02 PPC) on PowerPC at 8-bit color depth. Boots to the
      Welcome to Mantra II title window, starts a new game via File -> New Game, enters
      a character name and clicks Done, loads the starting Agrodor overworld with HUD
      and roaming NPCs, and walks right into the stone courtyard across 595 frontend
      ticks (564 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7951
runtime:
  executable_path: Mantra II v1.02/Mantra II v1.02 PPC
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: d3b31205262846fab6359347b18a830eb42b6237220d5c71f243395d86ec660e
    size_bytes: 1316287
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/m/
    - https://www.vintageapplemac.com/files/games/Mantra%20II%20v1.02.sit
    - https://github.com/benletchford/systemless/issues/7951
    license: Freeware
    rights_holder: The Syzygy Cult
    permission: >-
      Original freeware distribution by The Syzygy Cult. The bundled About the Syzygy
      Cult document states that Syzygy Cult Software provides quality software to the
      Macintosh community free of all charge and will never charge a penny for any of
      it.
    notes: >-
      Original StuffIt archive containing Mantra II v1.02 (both 68K and native
      PowerPC executables, game data, map, music, and documentation; 1,316,287 bytes, SHA-256
      d3b31205262846fab6359347b18a830eb42b6237220d5c71f243395d86ec660e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 933e4c7ac74edcff17a85894eb188cb5d0561b2eaa2ae3406772b6a6b94d5be6
    size_bytes: 23198
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7951
    rights_holder: The Syzygy Cult
    permission: >-
      Fresh Systemless capture from the freely redistributable Mantra II 1.02
      Macintosh freeware distribution.
    notes: >-
      640-by-480 content-only PowerPC 8-bit gameplay capture showing the starting
      Agrodor overworld, HUD, and roaming NPCs after walking right into the stone
      courtyard, excluding the Classic Mac menu bar and framing.
references:
- https://www.vintageapplemac.com/software/games/m/
- https://www.vintageapplemac.com/files/games/Mantra%20II%20v1.02.sit
- https://github.com/benletchford/systemless/issues/7951
---

Mantra II: The Blood of Saric is a 1997 Classic Macintosh freeware action-RPG by
The Syzygy Cult and the sequel to *Mantra*. Set nearly two centuries after the
first game, you play as the last true descendant of Saric setting out from the
island of Agrodor to confront the returning forces of darkness.

![Mantra II overworld gameplay](https://assets.systemless.org/catalogue/media/sha256/93/933e4c7ac74edcff17a85894eb188cb5d0561b2eaa2ae3406772b6a6b94d5be6.png)

Choose **File -> New Game** to name your character and begin. Move with the
arrow keys, walk into characters to interact, and explore the island.
