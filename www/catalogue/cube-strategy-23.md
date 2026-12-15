---
id: cube-strategy-23
kind: game
title: Cube Strategy 2.3
summary: >-
  Classic Macintosh 3D dots-and-boxes strategy game by Steven Goldberg where
  players take turns placing cube surfaces in three dimensions to claim cubes against a
  human or computer opponent.
developer: Steven Goldberg
publisher: Steven Goldberg
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 1546f27f7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cube Strategy v2.3 BinHex
      StuffIt archive on Classic 68K at 800x600. Dismisses the Cube Strategy 3D intro
      dialog, opens the Cube Wars 1 board, places two player surfaces, receives two computer
      opponent replies, and ticks the game timer from 120 to 117 seconds over 405
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7854
runtime:
  executable_path: Cube Strategy v2.3
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5146990942da39a6acd8117a1673fd7af2b4cb28406951ed9811ca2054c7ba98
    size_bytes: 220362
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/cube-strategy-23.hqx
    - https://github.com/benletchford/systemless/issues/7854
    license: Shareware
    rights_holder: Steven Goldberg
    permission: >-
      Author-submitted Info-Mac distribution by Steven Goldberg (1996) for public
      download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K Cube
      Strategy v2.3 application (220,362 bytes, SHA-256
      5146990942da39a6acd8117a1673fd7af2b4cb28406951ed9811ca2054c7ba98).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1d97edf9c12fcf526fb7405d03de4df305e3b87354659956e5e391e76451b180
    size_bytes: 605
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7854
    rights_holder: Steven Goldberg
    permission: >-
      Fresh Systemless capture from the freely redistributable Cube Strategy v2.3
      Macintosh Info-Mac distribution.
    notes: >-
      266-by-266 content-only Classic 68K gameplay capture showing the Cube Wars 1 3D
      board after two player moves and two computer opponent replies, with no Classic
      Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/cube-strategy-23.hqx
- https://github.com/benletchford/systemless/issues/7854
---

Cube Strategy 2.3 (Cube Strategy 3D) is a classic Macintosh three-dimensional
strategy game by Steven Goldberg. Players take turns placing vertical,
horizontal, and depth surfaces on a 3D grid to complete the six sides of a
cube, claiming completed cubes and earning extra turns against a human or
computer opponent.

![Cube Strategy 2.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/1d/1d97edf9c12fcf526fb7405d03de4df305e3b87354659956e5e391e76451b180.png)
