---
id: macqubic-32
kind: game
title: MacQubic 3.2
summary: >-
  Classic 1995 Macintosh fat-binary (PowerPC and 68K) 3D 4×4×4 tic-tac-toe
  board game with stacked perspective grids, computer opponent, and multiple
  difficulty levels.
developer: Eric D. Belsley and David A. Belsley
publisher: Info-Mac Archive
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 6fb12d50a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      PowerPC (--prefer-powerpc). Dismisses the opening dialog, renders the four
      stacked 4x4 perspective grids, accepts player clicks across multiple planes
      (red X markers), and receives computer AI responses (blue O markers) across
      625 frontend ticks (625 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8084
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 6fb12d50a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      Classic 68K (--prefer-classic-68k). Dismisses the opening dialog, renders the
      four stacked 4x4 perspective grids, accepts player clicks across multiple
      planes, and receives computer AI responses across 595 frontend ticks (1,195
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8084
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
    expected_sha256: cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c
    expected_size: 65888
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
    - https://github.com/benletchford/systemless/issues/8084
    license: Freeware
    rights_holder: Eric D. Belsley and David A. Belsley
    permission: >-
      Freely redistributable Info-Mac Archive submission by authors Eric D. Belsley
      and David A. Belsley (August 1995).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat-binary (PowerPC
      and 68K) MacQubic 3.2 application (65,888 bytes, SHA-256
      cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macqubic-32/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8084
    rights_holder: Eric D. Belsley and David A. Belsley
    permission: >-
      Fresh Systemless capture from the freely redistributable MacQubic 3.2
      distribution.
---

**MacQubic 3.2** is a 1995 classic Macintosh fat-binary (PowerPC and 68K)
implementation of Qubic, the 3D 4×4×4 tic-tac-toe board game, by Eric D. Belsley
and David A. Belsley.

Click any square on the four stacked 4×4 perspective planes to place your red
**X** against the computer's blue **O**. Complete a straight line of four in
any horizontal, vertical, or 3D diagonal direction across the cube to win.

![MacQubic 3.2 gameplay screenshot](incoming/macqubic-32/gameplay.png)
