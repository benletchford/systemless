---
id: checker-warz
kind: game
title: CheckerWarz
summary: >-
  Classic Macintosh PowerPC checkers variant where jumping an opponent's piece
  triggers a head-to-head mini-game battle (such as Pong, Paint, or Mole) to decide
  the fate of the checkers, alongside Man vs. Man and Man vs. CPU modes.
developer: Spynos
publisher: Info-Mac
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: b1c5e3617
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged checker-warz-ppc.hqx archive on
      PowerPC (CheckerWarz PPC/CheckerWarz PPC). Verifies charityware notice (OK),
      game mode dialog (Man Vs. CPU), 8x8 checkerboard rendering with red and grey pieces,
      dragging a red piece diagonally forward, and immediate CPU opponent response
      across 290 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8454
runtime:
  executable_path: CheckerWarz PPC/CheckerWarz PPC
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 417048092a37b85bb22d1849ccb4c100a40cfa91cc7bb8dc7b31af2669991e01
    size_bytes: 363971
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/checker-warz-ppc.hqx
    - https://github.com/benletchford/systemless/issues/8454
    license: Shareware
    rights_holder: Spynos
    permission: >-
      Classic Macintosh charityware/shareware game submitted directly by the author
      (Spynos@aol.com) to the public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive checker-warz-ppc.hqx (363,971 bytes,
      SHA-256 417048092a37b85bb22d1849ccb4c100a40cfa91cc7bb8dc7b31af2669991e01)
      containing PowerPC executable CheckerWarz PPC/CheckerWarz PPC.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2dd89ed318ea2822812078a8f43d82e8b387d9e3e115299848b4edeee413b269
    size_bytes: 105269
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8454
    license: Shareware
    rights_holder: Spynos
    permission: Captured from the unchanged checker-warz-ppc.hqx archive running in Systemless.
---

![CheckerWarz gameplay](https://assets.systemless.org/catalogue/media/sha256/2d/2dd89ed318ea2822812078a8f43d82e8b387d9e3e115299848b4edeee413b269.png)

**CheckerWarz** is a classic PowerPC Macintosh checkers game with an arcade
twist: in CheckerWarz mode, jumping an opponent's piece launches a mini-game
duel (including Pong, Paint, and Mole) to decide which checker survives. It
also includes standard Man vs. Man and Man vs. CPU checkers modes.
