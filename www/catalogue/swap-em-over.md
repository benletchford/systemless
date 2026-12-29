---
id: swap-em-over
kind: game
title: Swap 'Em Over 1.5.1
summary: >-
  Classic PowerPC Macintosh puzzle board game by Sevensquare where players place
  numbered orb clusters onto a gridded board to reach each level's target
  completion percentage before the timer runs out.
developer: Sevensquare
publisher: Sevensquare
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 28492a10a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Swap 'Em Over 1.5.1 BinHex
      archive (Swap 'em Over/Swap Em Over 1.5.1) on PowerPC. Launches to the
      splash screen and main menu, starts a new game, clears the level briefing,
      places four numbered orb clusters onto the grid, advances the piece queue,
      ticks the countdown timer, and updates completion percentage from 000 to
      003 across 700 frontend ticks (700 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8755
runtime:
  executable_path: Swap 'em Over/Swap Em Over 1.5.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/swap-em-over-15.hqx
    expected_sha256: 12840f2716b1bb55e1e398341cdb89be5bdec69488b82dbd13fe2bb0f1618d1e
    expected_size: 773662
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/swap-em-over-15.hqx
    - https://github.com/benletchford/systemless/issues/8755
    license: Shareware
    rights_holder: Sevensquare
    permission: >-
      Freely redistributable classic Macintosh shareware game by Sevensquare
      (Claes Jacobsson, Frank Houbaer, and Kristoffer Andsten), distributed
      through the Info-Mac archives (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing Swap 'em Over/Swap Em Over 1.5.1
      (773,662 bytes, SHA-256
      12840f2716b1bb55e1e398341cdb89be5bdec69488b82dbd13fe2bb0f1618d1e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/swap-em-over/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8755
    rights_holder: Sevensquare
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Swap
      'Em Over 1.5.1 classic Macintosh application.
    notes: >-
      Content-only 640x480 gameplay capture of Swap 'Em Over 1.5.1 on PowerPC
      showing the gridded board mid-game with four placed orb clusters, the
      active countdown timer, completion percentage readout, and upcoming piece
      queue, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/swap-em-over-15.hqx
- https://github.com/benletchford/systemless/issues/8755
---

![Swap 'Em Over 1.5.1 gameplay](incoming/swap-em-over/screenshot.png)

Place numbered orb clusters onto the board in **Swap 'Em Over 1.5.1**, a classic
1997 PowerPC Macintosh puzzle board game by **Sevensquare** (programming by
Claes Jacobsson, music by Frank Houbaer, graphics by Kristoffer Andsten). Fill
the grid around obstacles to reach each level's target completion percentage
before the countdown timer expires.

## Getting Started

- Click through the title splash screen, then click **New Game** to begin.
- Click the level briefing overlay to start the clock and reveal the board.
- Click empty cells on the grid to place the next numbered orb cluster from the
  queue on the right and build your completion percentage.
