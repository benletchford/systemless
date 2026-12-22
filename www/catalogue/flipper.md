---
id: flipper
kind: game
title: Flipper 1.2
summary: >-
  Classic 68K Macintosh color strategy board game by Joe Strout where one or two
  players clone and jump discs across a resizable grid to flip adjacent opponent
  pieces, featuring optional random barriers and two computer opponent levels.
developer: Joe Strout
publisher: Joe Strout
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
    systemless_version: ecd806f81
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Flipper 1.2 BinHex archive
      (Flipper.cpt/Flipper) on 68K. Launches directly to the 7x7 color board,
      selects and clones Blue discs, jumps across two squares, plays against the
      Red computer opponent, and flips adjacent pieces across 532 frontend ticks
      (1,132 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8741
runtime:
  executable_path: Flipper.cpt/Flipper
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flipper.hqx
    expected_sha256: a8f6e50df9cb3c06702fe823876d5e02e5aa5385f8c06d524eceb7a8c94fac36
    expected_size: 96422
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flipper.hqx
    - https://github.com/benletchford/systemless/issues/8741
    license: Freeware
    rights_holder: Joe Strout
    permission: >-
      Freely redistributable classic Macintosh freeware game by Joe Strout,
      submitted directly to the Info-Mac archives (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing Flipper.cpt/Flipper (96,422 bytes,
      SHA-256 a8f6e50df9cb3c06702fe823876d5e02e5aa5385f8c06d524eceb7a8c94fac36).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/flipper/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8741
    rights_holder: Joe Strout
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Flipper
      1.2 classic Macintosh application.
    notes: >-
      Content-only 236x236 gameplay capture of Flipper 1.2 on 68K showing the
      7x7 color board mid-game with Blue and Red pieces after cloning, jumping,
      and flipping adjacent opponent discs, with no Classic Mac menu bar or host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flipper.hqx
- https://github.com/benletchford/systemless/issues/8741
---

![Flipper 1.2 gameplay](incoming/flipper/screenshot.png)

Outmaneuver the computer or a second human player in **Flipper 1.2**, a classic
1993 68K Macintosh color strategy board game by **Joe Strout**. Clone pieces to
adjacent squares or leap two spaces to flip neighboring opponent discs to your
color, with customizable board dimensions from 3×3 to 11×11 and optional random
barriers.

## Getting Started

- Click one of your **Blue** discs, then click an adjacent empty square to clone
  it or a square two spaces away to jump.
- Landing next to **Red** discs flips them to your color.
- Use the **Game** and **Options** menus to adjust board size, toggle barriers,
  or switch between human and computer opponents.
