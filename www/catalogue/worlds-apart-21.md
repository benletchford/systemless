---
id: worlds-apart-21
kind: game
title: "Worlds Apart 2.1"
summary: >-
  Award-winning 1999 Macintosh interactive fiction game by Suzanne Britton,
  bundled with the HyperTADS 1.1.3 multimedia TADS interpreter for PowerPC and
  68K.
developer: "Suzanne Britton"
publisher: "Suzanne Britton"
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 1d3468753
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (worlds-apart-21.hqx) on PowerPC. Boots cleanly into HyperTADS 1.1.3,
      opens Worlds Apart/worlds.gam via File -> Open, renders the opening
      Ocean Floor scene, and responds to interactive commands (look advancing
      to Ocean Shore, and wake) with zero budget-exhausted frames across 719
      frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9583
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 1d3468753
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (worlds-apart-21.hqx) on Classic 68K. Boots cleanly into HyperTADS 1.1.3,
      opens Worlds Apart/worlds.gam via File -> Open, renders the opening
      Ocean Floor scene, and responds to interactive commands (look advancing
      to Ocean Shore, and wake) with zero budget-exhausted frames across 719
      frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9583
runtime:
  executable_path: "Worlds Apart/HyperTADS 1.1.3/HyperTADS"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/worlds-apart-21.hqx
    expected_sha256: 1d4a00705af8f07e0d90e3f61d274c840379b49e76eaf7c3e980afd2efd4e338
    expected_size: 1691382
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/worlds-apart-21.hqx
    - https://github.com/benletchford/systemless/issues/9583
    license: Freeware (public archive redistribution permitted)
    rights_holder: "Suzanne Britton"
    permission: >-
      Info-Mac submission header by Andrew Plotkin (erkyrath@eblong.com) for
      Worlds Apart v2.1 states: "This work is copyrighted freeware. The game
      package may be distributed on all public archives."
    notes: >-
      Original BinHex archive worlds-apart-21.hqx (1,691,382 bytes, SHA-256
      1d4a00705af8f07e0d90e3f61d274c840379b49e76eaf7c3e980afd2efd4e338),
      containing Worlds Apart (worlds.gam) and the fat PowerPC/68K HyperTADS
      1.1.3 interpreter.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/worlds-apart-21/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9583
    license: Freeware (public archive redistribution permitted)
    rights_holder: "Suzanne Britton"
    permission: >-
      Fresh Systemless capture from the unchanged worlds-apart-21.hqx archive.
    notes: >-
      Content-only 800x580 capture of Worlds Apart 2.1 running in HyperTADS
      1.1.3 on PowerPC after opening worlds.gam and entering the look and wake
      commands.
---

![Worlds Apart 2.1 gameplay screenshot in HyperTADS 1.1.3 showing Ocean Shore](incoming/worlds-apart-21/screenshot.png)

*Worlds Apart: An Interactive Fugue* (1999) is an award-winning interactive
fiction adventure by Suzanne Britton, winner of four XYZZY Awards including
Best Game of 1999. Bundled with the fat PowerPC/68K HyperTADS 1.1.3
interpreter, it explores a dreamlike world of shifting perspectives and
memories.

## Getting Started

1. Choose **File → Open...** (or press **⌘O**).
2. Click **Desktop**, open **Worlds Apart**, and select **`worlds.gam`**.
3. Type standard interactive fiction commands such as `look`, `about`,
   `instructions`, or `hint`.
