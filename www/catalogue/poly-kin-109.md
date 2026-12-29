---
id: poly-kin-109
kind: game
title: Poly-Kin 1.09
summary: >-
  Classic Macintosh 68K shareware falling-block puzzle game by S. T. Han where
  players steer, rotate, and drop clusters of colored squares to connect four
  or more matching blocks.
developer: S. T. Han
publisher: S. T. Han
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: e83eca836
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged poly-kin-109.hqx archive
      on Classic 68K (Poly-Kin 1.09.cpt/Poly-Kin Folder/Poly-Kin 1.09).
      Verifies dismissing the startup splash dialog, opening the Poly-Kin and
      Options -> Configure Key... menus, moving the active falling piece left
      (4), rotating (5), hard-dropping (0) onto the stack, spawning and
      shifting (6) the next piece, and updating the preview boxes across 270
      frontend ticks (870 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8512
runtime:
  executable_path: Poly-Kin 1.09.cpt/Poly-Kin Folder/Poly-Kin 1.09
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/poly-kin-109.hqx
    expected_sha256: 784b2eab19126fc1818cc69642fb69c9a119ecfa65ddd15e0adfa13410a2f0a4
    expected_size: 305534
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/poly-kin-109.hqx
    - https://github.com/benletchford/systemless/issues/8512
    license: Shareware
    rights_holder: S. T. Han
    permission: >-
      Shareware by S. T. Han, distributed for public redistribution through the
      Info-Mac archive.
    notes: >-
      Original BinHex archive poly-kin-109.hqx (305,534 bytes, SHA-256
      784b2eab19126fc1818cc69642fb69c9a119ecfa65ddd15e0adfa13410a2f0a4)
      containing the Compact Pro archive with the Classic 68K Poly-Kin 1.09
      application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poly-kin-109/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8512
    license: Shareware
    rights_holder: S. T. Han
    permission: >-
      Captured from the unchanged poly-kin-109.hqx archive running in Systemless.
---

![Poly-Kin 1.09 gameplay](incoming/poly-kin-109/gameplay.png)

**Poly-Kin 1.09** is a classic Macintosh 68K shareware falling-block puzzle game
by S. T. Han. Players position, rotate, and drop clusters of colored squares to
connect groups of four or more matching colors and keep the playfield clear.
