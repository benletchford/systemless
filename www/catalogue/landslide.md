---
id: landslide
kind: game
title: LandSlide
summary: >-
  Classic 68K Macintosh color Hex strategy board game by John O'Fallon where
  two players alternate placing red and green hexagonal tiles to build an
  unbroken path connecting opposite sides of the board.
developer: John O'Fallon
publisher: Maxum Development Corp.
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 7fe75dc57
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged LandSlide BinHex archive
      (LandSlide ƒ/LandSlide) on 68K. Boots cleanly to the shareware splash
      screen, dismisses on click to the color 16x16 hexagonal board, accepts
      alternating player clicks to place red and green hex tiles, updates the
      turn prompt and move/time counters, and completes 360 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8780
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
    - https://github.com/benletchford/systemless/issues/8780
    license: Shareware
    rights_holder: Maxum Development Corp.
    permission: >-
      Freely redistributable classic Macintosh shareware game ("LandSlide is a
      ShareWare product. If you enjoy it, please register by sending $10 to
      Maxum Development Corp.") distributed in the Info-Mac archives
      (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing LandSlide ƒ/LandSlide (52,438 bytes,
      SHA-256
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
    - https://github.com/benletchford/systemless/issues/8780
    rights_holder: Maxum Development Corp.
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      LandSlide classic Macintosh application.
    notes: >-
      Content-only 506x297 gameplay capture of LandSlide on 68K showing six
      alternating red and green hex placements in progress, with no Classic Mac
      menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
- https://github.com/benletchford/systemless/issues/8780
---

![LandSlide gameplay](incoming/landslide/screenshot.png)

Connect opposite edges of the hexagonal grid in **LandSlide**, a 1993 68K
Macintosh color Hex strategy board game by **John O'Fallon** (**Maxum
Development Corp.**). Players alternate claiming hexagons while blocking their
opponent's path across the board.

## Getting Started

- Click the splash screen to reveal the hexagonal board.
- Click any empty hexagon to place your colored tile (Red connects the left and
  right edges; Green connects the top and bottom edges).
- Use the **Opponent** and **Options** menus to configure game settings.
