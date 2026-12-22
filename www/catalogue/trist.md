---
id: trist
kind: game
title: Trist
summary: >-
  Classic 1994 68K Macintosh Mancala-style board strategy game by Tom Gooding
  where you sow stones around a 10-pit wooden board to land on squares with
  two or three stones and capture them against a computer or human opponent.
developer: Tom Gooding
publisher: Tom Gooding
year: 1994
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
    systemless_version: 2f578564c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Trist BinHex archive
      (Trist.cpt/Trist/Trist) on 68K. Launches directly to the Trist board,
      starts a Human vs Computer match, sows the player's 4 stones
      counter-clockwise from bottom pit 2 with Stone Drop audio, and the
      Computer responds by sowing top pit 4 counter-clockwise across 462
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8712
runtime:
  executable_path: Trist.cpt/Trist/Trist
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/trist.hqx
    expected_sha256: a03e61b7fc70e71de5f0a75fcb33a458022aa3ebe1a89e58066f941fc757b3f4
    expected_size: 170856
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/trist.hqx
    - https://github.com/benletchford/systemless/issues/8712
    license: Shareware
    rights_holder: Tom Gooding
    permission: >-
      Freely redistributable classic Macintosh shareware game ($5 requested)
      submitted by the author Tom Gooding (tgooding@iastate.edu) to the
      Info-Mac archives (/info-mac/game/brd/) on 9 May 1994.
    notes: >-
      Original BinHex archive containing Trist.cpt/Trist/Trist (170,856
      bytes, SHA-256
      a03e61b7fc70e71de5f0a75fcb33a458022aa3ebe1a89e58066f941fc757b3f4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/trist/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8712
    rights_holder: Tom Gooding
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Trist classic Macintosh application.
    notes: >-
      Content-only 511x342 gameplay capture of Trist on 68K showing the
      10-pit wooden board and scoreboard after both Human and Computer
      sowing moves, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/trist.hqx
- https://github.com/benletchford/systemless/issues/8712
---

![Trist gameplay](incoming/trist/screenshot.png)

Sow stones around the wooden board in **Trist** (1994), **Tom Gooding**'s
classic 68K Macintosh Mancala-style board strategy game. Pick up the stones
from one of your pits and distribute them counter-clockwise around the board,
aiming to land on squares with two or three stones to capture them and score
points.

## Getting Started

- Click on the board to begin a match, then click any of your five bottom
  pits to sow its stones counter-clockwise.
- Use the **Players** menu to play against the Computer or another human
  player, and choose from up to eight levels of difficulty.
- Use **File** and **Options** to start a new game or customize gameplay
  settings.
