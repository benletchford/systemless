---
id: backgammon
kind: game
title: Backgammon
summary: >-
  Classic Macintosh 68K freeware two-player Backgammon by Aaron Barnett with
  color and monochrome support, drag-and-drop checker movement, doubling cube,
  tournament tracking, and Turkish-style rules.
developer: Aaron Barnett
publisher: Aaron Barnett
year: 1993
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
    systemless_version: 8bae70aa2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Backgammon BinHex archive
      (Backgammon.sea/Backgammon) on classic 68K. Dismisses the player-names dialog, drags
      White checkers for both opening dice (4 and 6), rolls for Player 1 via Game ->
      Roll, and opens the About dialog across 435 frontend ticks (929 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7438
runtime:
  executable_path: Backgammon.sea/Backgammon
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: dc6d6d4ee528e7dfa532d84faf09bd4e5cd7c3e3a05d27309d50c9e8811c9f44
    size_bytes: 101071
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/backgammon.hqx
    - https://github.com/benletchford/systemless/issues/7438
    license: Freeware
    rights_holder: Aaron Barnett
    permission: "Author-submitted freeware in the original Info-Mac distribution (backgammon.hqx, From: Aaron Barnett <C2MXBAR@FRE.TOWSON.EDU>, 8 Mar 1993), with explicit redistribution grant in the About dialog: \"This implementation of Backgammon is © 1993 by Aaron Barnett. You may freely copy and use this program, but you may not alter or sell it.\""
    notes: >-
      Original BinHex-encoded self-extracting archive containing Backgammon (101,071
      bytes, SHA-256 dc6d6d4ee528e7dfa532d84faf09bd4e5cd7c3e3a05d27309d50c9e8811c9f44).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 411e181b57de594a069074830bcad965e9bef25c10d3c66f33a35b3234e5c0c5
    size_bytes: 6114
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7438
    rights_holder: Aaron Barnett
    permission: >-
      Fresh Systemless capture from the freely redistributable Backgammon Macintosh
      freeware application.
    notes: >-
      508-by-340 content-only classic 68K gameplay capture showing the color
      Backgammon board in progress after White's opening moves and Black's roll, excluding the
      Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/backgammon.hqx
- https://github.com/benletchford/systemless/issues/7438
---

![Backgammon gameplay](https://assets.systemless.org/catalogue/media/sha256/41/411e181b57de594a069074830bcad965e9bef25c10d3c66f33a35b3234e5c0c5.png)

Play **Backgammon** (1993), **Aaron Barnett's** classic Macintosh 68K freeware
two-player adaptation of the board game. Features color and monochrome display
support, drag-and-drop checker movement, a doubling cube, tournament status
tracking, and optional Turkish-style rules.

## Controls

- **Mouse** — Drag checkers from point to point to play your rolled dice
- **Menus** — Use **Game → Roll** (`⌘R`) to roll the dice, **Game → Double Game** (`⌘D`) to offer a double, **Game → Turn Status** (`⌘T`) to inspect remaining dice moves, and **Game → Turkish Style** to toggle variant rules
