---
id: tic-tac-toe-4d-11
kind: game
title: "TicTacToe4D 1.1"
summary: >-
  Four-dimensional 4x4x4x4 tic-tac-toe board game by Aaron Iba featuring Human
  vs. Human, Human vs. Computer, and Computer vs. Computer modes with four AI
  difficulty levels.
developer: Aaron Iba
publisher: Aaron Iba
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
runtime:
  executable_path: "TicTacToe4Dƒ/TicTacToe4D(PPC)v1.1"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: b296e083d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged tic-tac-toe-4d-11.hqx
      archive on PowerPC (TicTacToe4Dƒ/TicTacToe4D(PPC)v1.1). Boots cleanly to
      the 4D tic-tac-toe title screen, opens File -> New Game, starts a Human
      vs. Computer match, accepts player X placement on the 4x4x4x4 board, and
      receives the computer AI's O response across 775 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8976
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/tic-tac-toe-4d-11.hqx
    expected_sha256: c580af88415eb6b3964840cdb0494d55819d2249e80785ae459724c870168300
    expected_size: 500862
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/tic-tac-toe-4d-11.hqx
    - https://github.com/benletchford/systemless/issues/8976
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Aaron Iba
    permission: >-
      Author-submitted freeware release uploaded directly to the Info-Mac
      archive by Aaron Iba (aaroniba@gte.net); submission notice states
      "it's FREE".
    notes: >-
      Original BinHex-encoded archive tic-tac-toe-4d-11.hqx (500,862 bytes,
      SHA-256 c580af88415eb6b3964840cdb0494d55819d2249e80785ae459724c870168300),
      containing TicTacToe4D(PPC)v1.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/tic-tac-toe-4d-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8976
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Aaron Iba
    permission: >-
      Captured from the unchanged tic-tac-toe-4d-11.hqx archive running in
      Systemless.
---

![TicTacToe4D 1.1 gameplay](incoming/tic-tac-toe-4d-11/screenshot.png)

**TicTacToe4D 1.1** is a classic PowerPC Macintosh four-dimensional tic-tac-toe
game by Aaron Iba. Play on a 4x4x4x4 hypercube grid against another human or a
computer opponent with four difficulty levels (Random, Easy, Challenging, and
Difficult), or watch Computer vs. Computer matches.
