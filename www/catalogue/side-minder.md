---
id: side-minder
kind: game
title: SideMinder! 1.1
summary: >-
  Classic 1996 68K Macintosh color-matching board strategy game by John V.
  Holder where you and the computer take turns placing 3D colored tiles on
  customizable boards to match as many adjacent sides as possible.
developer: John V. Holder
publisher: John V. Holder
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 7a4ee2d61
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SideMinder! 1.1 BinHex
      archive (SideMinder! Folder/SideMinder! 1.1) on 68K. Launches directly
      to the SideMinder! board, places the Player's 3D colored tile on the
      center grid square (decrementing remaining tiles from 35 to 34), and
      the Computer responds by placing an adjacent matching 3D tile and
      scoring 15 points (decrementing Computer's remaining tiles from 35 to
      34) across 380 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8710
runtime:
  executable_path: SideMinder! Folder/SideMinder! 1.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/side-minder-11.hqx
    expected_sha256: 4e520093e4788745cf8429baab2480e1c00fcb176aaa28aae801e338d6cc2568
    expected_size: 117809
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/side-minder-11.hqx
    - https://github.com/benletchford/systemless/issues/8710
    license: Shareware
    rights_holder: John V. Holder
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by
      the author John V. Holder to the Info-Mac archives; the in-game About
      dialog states "This game is shareware. If you don't use it, pass it
      along to a friend."
    notes: >-
      Original BinHex archive containing SideMinder! Folder/SideMinder! 1.1
      (117,809 bytes, SHA-256
      4e520093e4788745cf8429baab2480e1c00fcb176aaa28aae801e338d6cc2568).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/side-minder/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8710
    rights_holder: John V. Holder
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      SideMinder! 1.1 classic Macintosh application.
    notes: >-
      Content-only 504x260 gameplay capture of SideMinder! 1.1 on 68K showing
      the Player and Computer 3D colored tiles placed on the board with
      Computer scoring 15 points, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/side-minder-11.hqx
- https://github.com/benletchford/systemless/issues/8710
---

![SideMinder! 1.1 gameplay](incoming/side-minder/screenshot.png)

Match colored edges in **SideMinder! 1.1** (1996), **John V. Holder**'s
classic 68K Macintosh board strategy game. Take turns placing 3D colored
tiles onto the grid so their edges match neighboring tiles—the more sides you
match at once, the higher your score.

## Getting Started

- Click any open grid marker on the board to place your current 3D colored
  tile; the Computer immediately takes its turn.
- Use the **Options** menu to choose from multiple playing boards, enable
  piece rotation, adjust the number of colors, or change difficulty levels.
- Use **File** to start a new game or switch to tournament mode.
