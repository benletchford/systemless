---
id: waste-of-time-11
kind: game
title: Waste of Time 1.1
summary: >-
  Classic 68K Macintosh 256-color ball-pushing puzzle game by Chris Alonso
  where you guide a character through tiled mazes to push blue orbs into
  targets and clear levels against the clock.
developer: Chris Alonso
publisher: Chris Alonso
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: e38c60bac
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Waste of Time 1.1 BinHex
      archive (BinHex File/Waste1.1) on 68K. Boots cleanly to the fractal title
      screen, opens the bundled Modules/Some Levels pack via File -> Open,
      renders the 256-color puzzle grid and timer sidebar, accepts directional
      keyboard input (8/4/6/2) to move and push blue orbs into targets, clears
      Level 1, and advances to Level 2 across 370 frontend ticks (937 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8778
runtime:
  executable_path: BinHex File/Waste1.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/waste-of-time-11.hqx
    expected_sha256: 07e2198f3381251d1ecb21dcdb773a9588d538e5324cee99171987bcfc523021
    expected_size: 593542
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/waste-of-time-11.hqx
    - https://github.com/benletchford/systemless/issues/8778
    license: Shareware
    rights_holder: Chris Alonso
    permission: >-
      Freely redistributable classic Macintosh shareware game ("This program is
      Shareware. Money is appreciated, but not expected.") distributed in the
      Info-Mac archives (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing Waste1.1 and the bundled Modules/Some
      Levels pack (593,542 bytes, SHA-256
      07e2198f3381251d1ecb21dcdb773a9588d538e5324cee99171987bcfc523021).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/waste-of-time-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8778
    rights_holder: Chris Alonso
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Waste
      of Time 1.1 classic Macintosh application.
    notes: >-
      Content-only 612x424 gameplay capture of Waste of Time 1.1 on 68K showing
      Level 1 in progress as the player pushes the blue orb toward the target,
      with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/waste-of-time-11.hqx
- https://github.com/benletchford/systemless/issues/8778
---

![Waste of Time 1.1 gameplay](incoming/waste-of-time-11/screenshot.png)

Push orbs through tiled mazes in **Waste of Time 1.1**, a 1995 68K Macintosh
256-color puzzle game by **Chris Alonso**. Load the included level pack and
clear each stage before the timer runs out.

## Getting Started

- Choose **File → Open** and open **Modules → Some Levels** to begin Level 1.
- Move with **8** (up), **2** (down), **4** (left), and **6** (right), or
  customize the controls in **Options → Set Keys…**.
