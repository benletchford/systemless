---
id: macqubic-32
kind: game
title: MacQubic 3.2
summary: >-
  Classic Macintosh fat-binary shareware 4x4x4 3D tic-tac-toe game by Eric David
  Belsley and David A. Belsley featuring perspective multi-plane boards, multiple
  skill levels, and a strong computer opponent.
developer: Eric David Belsley & David A. Belsley
publisher: Info-Mac Archive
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f502acdb5
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      PowerPC (--prefer-powerpc). Dismisses the shareware splash dialog, opens the
      4x4x4 3D perspective game board, places player X moves across multiple planes, and
      receives AI O counter-moves across 620 frontend ticks (620 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8033
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f502acdb5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      Classic 68K (--prefer-classic-68k). Dismisses the shareware splash dialog, opens
      the 4x4x4 3D perspective game board, places player X moves across multiple
      planes, and receives AI O counter-moves across 620 frontend ticks (1,220 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8033
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c
    size_bytes: 65888
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
    - https://github.com/benletchford/systemless/issues/8033
    license: Shareware
    rights_holder: Eric David Belsley & David A. Belsley
    permission: >-
      Freely redistributable Info-Mac shareware archive submitted directly by
      co-author David A. Belsley on 16 Aug 1995.
    notes: >-
      Original BinHex-encoded fat-binary (PowerPC and 68K) Macintosh application for
      MacQubic 3.2 (65,888 bytes, SHA-256
      cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4924a7b5f3694bef58829a8e9c3e3cf04600f323d372b47a705250584db8e7d2
    size_bytes: 2073
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8033
    rights_holder: Eric David Belsley & David A. Belsley
    permission: >-
      Fresh Systemless capture from the freely redistributable MacQubic 3.2
      distribution.
    notes: >-
      800-by-580 content-only PowerPC gameplay capture showing the 4x4x4 3D
      perspective grids with red player X pieces and blue AI O counter-moves.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
- https://github.com/benletchford/systemless/issues/8033
---

MacQubic 3.2 is a classic Macintosh fat-binary shareware 4×4×4 3D tic-tac-toe
game by Eric David Belsley and David A. Belsley. Compete against the computer
across four stacked 4×4 planes to complete a line of four in any row, column,
vertical stack, or 3D diagonal.

![MacQubic 3.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/49/4924a7b5f3694bef58829a8e9c3e3cf04600f323d372b47a705250584db8e7d2.png)

Click anywhere on the splash dialog to open the 3D board, then click any open
square on the four perspective planes to place your **X** and challenge the AI.
