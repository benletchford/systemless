---
id: mac-qubic
kind: game
title: MacQubic
summary: >-
  Classic 1995 Macintosh 3D (4x4x4) tic-tac-toe board game by Eric David Belsley
  and David A. Belsley, featuring an isometric four-plane board, multiple
  computer difficulty levels, and fat 68K/PowerPC support.
developer: Eric David Belsley & David A. Belsley
publisher: Eric David Belsley & David A. Belsley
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
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1d5d6304f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mac-qubic-32.hqx archive
      on PowerPC at 800x600. Boots MacQubic 3.2, displays the splash screen,
      renders the 4x4x4 isometric board, and completes player moves (red X) with
      computer counter-moves (blue O) across 520 frontend ticks (520 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8220
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1d5d6304f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-qubic-32.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Boots MacQubic 3.2,
      renders the 4x4x4 isometric board, and completes player moves (red X) with
      computer counter-moves (blue O) across 520 frontend ticks (1120 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8220
runtime:
  screen_size:
  - 640
  - 480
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
    - https://github.com/benletchford/systemless/issues/8220
    license: Shareware
    rights_holder: Eric David Belsley & David A. Belsley
    permission: >-
      Author-submitted shareware uploaded by David A. Belsley (BELSLEY@bcvms.bc.edu)
      to the Info-Mac Archive on 16 August 1995 for public redistribution.
    notes: >-
      Original BinHex-encoded archive mac-qubic-32.hqx (65,888 bytes, SHA-256
      cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c) containing
      the fat (PowerPC and 68K) MacQubic 3.2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ff96116add5d73e7c5afa4debbd41dd2dda3d86c548a25fc01e91379270bff6e
    size_bytes: 1542
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8220
    rights_holder: Eric David Belsley & David A. Belsley
    permission: >-
      Fresh Systemless capture from the freely redistributable MacQubic 3.2
      Info-Mac archive distribution.
    notes: >-
      270-by-289 content-only PowerPC gameplay capture showing the 4x4x4 isometric
      MacQubic board mid-game with player (red X) and computer (blue O) moves.
---

**MacQubic** (v3.2) is a 1995 Classic Macintosh three-dimensional (4×4×4)
tic-tac-toe strategy board game by Eric David Belsley and David A. Belsley.

![MacQubic gameplay](https://assets.systemless.org/catalogue/media/sha256/ff/ff96116add5d73e7c5afa4debbd41dd2dda3d86c548a25fc01e91379270bff6e.png)

Arrange four marks in a row across any horizontal, vertical, or diagonal line
through the four stacked 4×4 planes against the built-in computer opponent.
