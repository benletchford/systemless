---
id: the-bilestoad-demo
kind: game
title: The Bilestoad Demo 0.9e
summary: >-
  Classic Macintosh remake of Marc Goodman's cult top-down axe-fighting arena
  game, featuring 256-color gladiator duels, shields, limbs, and multi-panel
  island minimaps on both 68K and PowerPC.
developer: Marc Goodman
publisher: Marc Goodman
year: 1995
architectures:
- 68k
- ppc
default_architecture: ppc
category: Action
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: f542d30a1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged bilestoad-09e-demo.hqx
      archive on PowerPC (Bilestoad Pre-demo/Bilestoad v0.9e, 8-bit color).
      Verifies dismissing the welcome, registration, and objective dialogs,
      entering the top-down arena, live gladiator combat and minimap tracking,
      and human keyboard input across 675 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8524
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: f542d30a1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bilestoad-09e-demo.hqx
      archive on classic 68K (Bilestoad Pre-demo/Bilestoad v0.9e, 8-bit color).
      Verifies dismissing the welcome, registration, and objective dialogs and
      entering live top-down gladiator combat across 675 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8524
runtime:
  executable_path: Bilestoad Pre-demo/Bilestoad v0.9e
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    expected_sha256: 309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e
    expected_size: 3393293
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    - https://github.com/benletchford/systemless/issues/8524
    license: Commercial Demo (freely redistributable)
    rights_holder: Marc Goodman
    permission: >-
      Official pre-release demonstration version of The Bilestoad submitted to
      the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex archive bilestoad-09e-demo.hqx (3,393,293 bytes, SHA-256
      309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-bilestoad-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8524
    license: Commercial Demo (freely redistributable)
    rights_holder: Marc Goodman
    permission: >-
      Captured from the unchanged bilestoad-09e-demo.hqx archive running in
      Systemless.
---

![The Bilestoad Demo 0.9e gameplay](incoming/the-bilestoad-demo/gameplay.png)

**The Bilestoad Demo 0.9e** is Marc Goodman's 1995 Macintosh remake of his cult
1982 Apple II top-down axe-fighting game. Two gladiators ("meatlings") duel
across island arenas with axes and shields, tracked live on a three-panel
minimap sidebar, running natively on both PowerPC and classic 68K Macs.
