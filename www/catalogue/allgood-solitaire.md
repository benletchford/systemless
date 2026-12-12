---
id: allgood-solitaire
kind: game
title: Allgood Solitaire 3.1
summary: >-
  Classic Macintosh PowerPC shareware solitaire collection by Mike Perry (Allgood
  Software) featuring 65 solitaire variations including Klondike, Pyramid,
  Canfield, Will O Wisp, and Monte Carlo, with undo/redo, pile peeking, and statistics.
developer: Mike Perry
publisher: Allgood Software
year: 2003
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: b915d55d0
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Allgood Solitaire 3.1 BinHex
      archive (Allgood Solitaire 3.1/Allgood Solitaire v3.1) on PowerPC. Dismisses the
      shareware registration dialog and Tip of the Day window, clicks the stock pile to
      deal three cards (Jack of Diamonds, 5 of Clubs, 4 of Clubs) to the waste pile, and
      drags the Queen of Spades onto the King of Diamonds, automatically flipping the
      underlying 5 of Hearts face-up across 535 frontend ticks (535 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7432
runtime:
  executable_path: Allgood Solitaire 3.1/Allgood Solitaire v3.1
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 382cd22a3e14e36ee117e3e68022861da736ee31f7767afd2fc2ede6cadc3df0
    size_bytes: 2265853
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/allgood-solitaire-31.hqx
    - https://github.com/benletchford/systemless/issues/7432
    license: Shareware
    rights_holder: Mike Perry / Allgood Software
    permission: "Author-submitted shareware in the original Info-Mac distribution (allgood-solitaire-31.hqx, From: Mike Perry <trick@allgoodsw.com>), submitted for free public redistribution on the Info-Mac archive."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Allgood Solitaire v3.1 and
      Register (2,265,853 bytes, SHA-256
      382cd22a3e14e36ee117e3e68022861da736ee31f7767afd2fc2ede6cadc3df0).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 619cad6f4e0e82af499cb7b44eb7b200d9abab6b8c8f579524e0d2e5c890ea53
    size_bytes: 94738
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7432
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Allgood Solitaire 3.1
      Macintosh shareware application.
    notes: >-
      634-by-438 content-only PowerPC gameplay capture showing a Klondike game in
      progress on the green felt table with dealt waste cards, foundation Ace of Clubs,
      and Queen of Spades moved onto King of Diamonds, excluding the Classic Mac menu
      bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/allgood-solitaire-31.hqx
- https://github.com/benletchford/systemless/issues/7432
---

![Allgood Solitaire 3.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/61/619cad6f4e0e82af499cb7b44eb7b200d9abab6b8c8f579524e0d2e5c890ea53.png)

Play **Allgood Solitaire 3.1** (2003), **Mike Perry's** classic Macintosh PowerPC
shareware solitaire collection from **Allgood Software**, featuring 65 solitaire
variations—from Klondike, Pyramid, and Canfield to Will O Wisp and Monte
Carlo—with undo/redo, pile peeking, and game statistics.

## Controls

- **Mouse** — Click the stock pile to deal cards, drag cards or stacks between tableau columns, and double-click or drag cards to the foundation piles
- **Menus** — Switch between all 65 solitaire games under **Games (A-F)** and **Games (G-Z)**, or adjust rules and appearance under **Options**
