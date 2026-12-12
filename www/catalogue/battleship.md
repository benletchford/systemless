---
id: battleship
kind: game
title: Battleship 2.0.2
summary: "Classic Macintosh 68K shareware adaptation of Battleship by John Lindal featuring computer and two-player modes, drag-and-drop fleet placement, and three rule variants: one shot per turn, one shot per ship, and shoot until you miss."
developer: John Lindal
publisher: John Lindal
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 45cd3d66e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Battleship 2.0.2 BinHex archive
      (Battleship 2.0.2.sea/Battleship 2.0.2) on classic 68K. Dismisses the shareware
      splash dialog, starts a new game via File -> New Game, chooses to go first, drags
      the Aircraft Carrier to a new grid position, locks in fleet placement via File
      -> Done, and exchanges 5 shots with the computer opponent across 1,105 frontend
      ticks (1,629 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7434
runtime:
  executable_path: Battleship 2.0.2.sea/Battleship 2.0.2
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 7f875fd797433d81406bccc4e480bcbf99220e11a75645744d58e24dfe63c1c2
    size_bytes: 187454
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/battleship-202.hqx
    - https://github.com/benletchford/systemless/issues/7434
    license: Shareware
    rights_holder: John Lindal
    permission: "Author-submitted shareware in the original Info-Mac distribution (battleship-202.hqx, From: jafl@Alice.Wonderland.Caltech.EDU (John Lindal), 14 Aug 1994), submitted for free public redistribution on the Info-Mac archive."
    notes: >-
      Original BinHex-encoded self-extracting archive containing Battleship 2.0.2
      (187,454 bytes, SHA-256
      7f875fd797433d81406bccc4e480bcbf99220e11a75645744d58e24dfe63c1c2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2463e51bfd903b71e727bd35849bdc7f319dcbbbbeb9dea6825f5538d57e52c4
    size_bytes: 1570
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7434
    rights_holder: John Lindal
    permission: >-
      Fresh Systemless capture from the freely redistributable Battleship 2.0.2
      Macintosh shareware application.
    notes: >-
      488-by-289 content-only classic 68K gameplay capture showing both naval grids
      in progress with the player's five-ship fleet positioned on the left and five
      exchanged shots marked across both boards, excluding the Classic Mac menu bar, window
      title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/battleship-202.hqx
- https://github.com/benletchford/systemless/issues/7434
---

![Battleship 2.0.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/24/2463e51bfd903b71e727bd35849bdc7f319dcbbbbeb9dea6825f5538d57e52c4.png)

Play **Battleship 2.0.2** (1994), **John Lindal's** classic Macintosh 68K
shareware adaptation of the naval strategy game. Play against the computer or a
friend with drag-and-drop fleet placement and three rule variants: one shot per
turn, one shot per ship, and shoot until you miss.

## Controls

- **Mouse** — Drag ships on the left grid to position your fleet, then click squares on the right grid to fire at your opponent's fleet
- **Menus** — Choose **File → New Game** (`⌘N`) to start, **File → Done** (`⌘D`) to lock in your fleet placement, and adjust **Players**, **Rules**, and **Skill** before starting
