---
id: landslide
kind: game
title: LandSlide
summary: >-
  Classic 1993 68K Macintosh 256-color strategy board game by John O'Fallon and
  Maxum Development Corp. where two players (human or computer) place pieces on
  a 16x16 hexagonal grid to connect opposite sides of the board.
developer: John O'Fallon
publisher: Maxum Development Corp.
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Board
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 242a9a0c2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged LandSlide BinHex archive
      (LandSlide ƒ/LandSlide) on 68K. Dismisses the ShareWare splash screen to
      the 16x16 hexagonal board, places multiple pieces with opponent responses,
      and verifies live Time and Moves HUD updates across 600 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8725
runtime:
  executable_path: LandSlide ƒ/LandSlide
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    expected_sha256: fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f
    expected_size: 52438
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    - https://github.com/benletchford/systemless/issues/8725
    license: Shareware
    rights_holder: Maxum Development Corp.
    permission: >-
      Freely redistributable classic Macintosh shareware game by John O'Fallon
      and Maxum Development Corp., submitted to the Info-Mac archives
      (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing LandSlide (52,438 bytes, SHA-256
      fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/landslide/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8725
    rights_holder: Maxum Development Corp.
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      LandSlide classic Macintosh application.
    notes: >-
      Content-only gameplay capture of LandSlide on 68K showing the 16x16
      hexagonal board mid-game with placed green and red pieces, turn
      indicator, and Time/Moves HUD, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
- https://github.com/benletchford/systemless/issues/8725
---

![LandSlide gameplay](incoming/landslide/screenshot.png)

Outmaneuver your opponent on a 16x16 hexagonal board in **LandSlide**, **John
O'Fallon** and **Maxum Development Corp.**'s classic 1993 256-color 68K
Macintosh strategy board game. Take turns placing pieces against a human or
computer opponent to connect opposite sides of the board with an unbroken chain
of your color.

## Getting Started

- Click the **LandSlide** splash screen to open the 16x16 hexagonal board.
- Click any empty hexagon to place your piece and build a path connecting your
  colored edges.
- Use the **Opponent** and **Options** menus to switch between human and
  computer play or adjust game settings.
