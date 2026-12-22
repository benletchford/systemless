---
id: chriss-tic-tac-toe
kind: game
title: Chris's Tic-Tac-Toe 1.0
summary: >-
  Classic 1995 FAT-binary (68K and PowerPC) Macintosh Tic-Tac-Toe board game by
  Christopher Lee Chin featuring glowing neon X and O tiles on a dark 3x3 grid.
developer: Christopher Lee Chin
publisher: Christopher Lee Chin
year: 1995
architectures:
- 68k
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 8948d5e96
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Chris's Tic-Tac-Toe 1.0
      BinHex archive (Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT) on PowerPC in 8-bit color.
      Dismisses the startup splash dialog, starts a new game via File -> New
      Game, and plays four alternating moves (center X, top-left O, bottom-left
      X, top-right O) across 315 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8700
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 8948d5e96
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chris's Tic-Tac-Toe 1.0
      BinHex archive (Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT) on Classic 68K in 8-bit
      color. Dismisses the startup splash dialog, starts a new game via File ->
      New Game, and plays four alternating moves (center X, top-left O,
      bottom-left X, top-right O) across 315 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8700
runtime:
  executable_path: Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chriss-tic-tac-toe-10.hqx
    expected_sha256: 7d5d6842ebba995d51862abe50eaa066652f85811bd48e8cf9bacc5f1b6293a4
    expected_size: 169822
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chriss-tic-tac-toe-10.hqx
    - https://github.com/benletchford/systemless/issues/8700
    license: Freeware
    rights_holder: Christopher Lee Chin
    permission: >-
      Freely redistributable classic Macintosh freeware game submitted by the
      author Christopher Lee Chin to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Tic-Tac-Toe ƒ/Tic-Tac-Toe FAT (169,822
      bytes, SHA-256
      7d5d6842ebba995d51862abe50eaa066652f85811bd48e8cf9bacc5f1b6293a4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chriss-tic-tac-toe/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8700
    rights_holder: Christopher Lee Chin
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Chris's
      Tic-Tac-Toe 1.0 classic Macintosh application.
    notes: >-
      Content-only 312x312 gameplay capture of Chris's Tic-Tac-Toe 1.0 on
      PowerPC in 8-bit color showing four alternating moves (two red X tiles and
      two blue O tiles) on the 3x3 board with no Classic Mac menu bar or host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chriss-tic-tac-toe-10.hqx
- https://github.com/benletchford/systemless/issues/8700
---

![Chris's Tic-Tac-Toe 1.0 gameplay](incoming/chriss-tic-tac-toe/screenshot.png)

Play a quick match of **Chris's Tic-Tac-Toe 1.0** (1995), **Christopher Lee
Chin**'s classic FAT-binary (68K and PowerPC) Macintosh board game with glowing
red **X** and blue **O** tiles on a dark 3x3 grid.

## Getting Started

- Click **OK** on the startup splash dialog to open the Tic-Tac-Toe board.
- Choose **File -> New Game** to begin a match, then click any open square on
  the 3x3 grid to place your mark.
- Use the **Options** menu to configure players and gameplay preferences.
