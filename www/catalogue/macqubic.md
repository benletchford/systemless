---
id: macqubic
kind: game
title: MacQubic 3.2
summary: >-
  Classic Macintosh 4x4x4 3D tic-tac-toe board game by Eric David Belsley and
  David A. Belsley with fat PowerPC and 68K code and a computer opponent.
developer: Eric David Belsley & David A. Belsley
publisher: Eric David Belsley & David A. Belsley
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Board
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: ef3236c32
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      PowerPC. Boots to the shareware splash dialog, dismisses it with Return to open
      the 4x4x4 3D board, places player X moves across multiple planes, and receives
      computer AI O responses across 545 frontend ticks (545 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8004
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: ef3236c32
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      Classic 68K. Boots to the shareware splash dialog, dismisses it with Return to
      open the 4x4x4 3D board, places player X moves across multiple planes, and receives
      computer AI O responses across 545 frontend ticks (1,145 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8004
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: incoming
    path: catalogue/incoming/macqubic/mac-qubic-32.hqx
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
    - https://github.com/benletchford/systemless/issues/8004
    license: Shareware
    rights_holder: Eric David Belsley & David A. Belsley
    permission: >-
      Freely redistributable shareware Info-Mac archive submitted directly by co-author
      David A. Belsley (BELSLEY@bcvms.bc.edu).
    notes: >-
      Original BinHex-encoded Macintosh archive for MacQubic 3.2 (65,888 bytes, SHA-256
      cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macqubic/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8004
    rights_holder: Eric David Belsley & David A. Belsley
    permission: Fresh Systemless capture from the freely redistributable MacQubic 3.2 distribution.
    notes: >-
      270-by-290 content-only PowerPC gameplay capture showing the four stacked 4x4
      green isometric planes with red X player moves and blue O computer responses.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
- https://github.com/benletchford/systemless/issues/8004
---

MacQubic 3.2 is a 1995 classic Macintosh 4×4×4 3D tic-tac-toe board game by
Eric David Belsley and David A. Belsley, compiled as a fat binary for both
PowerPC and 68K Macs.

Wait briefly or press **Return** to dismiss the shareware splash screen, then
click any square on the four stacked 4×4 planes to place your **X** and compete
against the computer's **O**.
