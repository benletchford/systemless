---
id: skat-doko-demo
kind: game
title: "Skat/Doppelkopf Demo (3.0/1.1)"
summary: >-
  Classic 68K Macintosh demo of the traditional German card games Skat 3.0,
  Doppelkopf 1.1, and Sheepshead with full-color card artwork and strong
  computer opponents.
developer: "John W. Sell"
publisher: "John W. Sell"
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 61e088e27
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (sk-doko-demo.hqx, SkatDokoE (3.01.1) Demo) on Classic 68K at 800x600.
      Boots cleanly to the game-selection dialog (Skat, Doppelkopf,
      Sheepshead), enters Skat, deals a full 10-card hand via Game -> New Deal,
      and progresses through bidding with AI opponents Müller and Schmidt with
      zero budget-exhausted frames across 558 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9482
runtime:
  executable_path: "SkatDokoE (3.01.1) Demo"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sk-doko-demo.hqx
    expected_sha256: fe8e4a1b11faf9c5addc7d0fb0d61f6a28fb2e6164a602446fa2eec54690ca68
    expected_size: 1757099
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sk-doko-demo.hqx
    - https://github.com/benletchford/systemless/issues/9482
    license: Demo (submitted to Info-Mac)
    rights_holder: "John W. Sell"
    permission: >-
      Author-submitted demo (From: jwsell@ACS.WOOSTER.EDU) distributed via the
      Info-Mac Archive (/info-mac/game/crd/sk-doko-demo.hqx) with explicit
      redistribution grant: "Permission to include this package on demo CDs is
      hereby given provided that the complete package is included."
    notes: >-
      Original BinHex archive sk-doko-demo.hqx (1,757,099 bytes, SHA-256
      fe8e4a1b11faf9c5addc7d0fb0d61f6a28fb2e6164a602446fa2eec54690ca68),
      containing the Classic 68K Skat/DokoE (3.0/1.1) Demo application and
      bundled documentation.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/skat-doko-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9482
    license: Demo (submitted to Info-Mac)
    rights_holder: "John W. Sell"
    permission: >-
      Fresh Systemless capture from the unchanged sk-doko-demo.hqx archive.
    notes: >-
      512x264 content-only 68K gameplay capture showing an active Skat bidding
      round with a dealt 10-card hand and AI opponents Müller and Schmidt.
---

![Skat/Doppelkopf Demo (3.0/1.1) gameplay](incoming/skat-doko-demo/screenshot.png)

**Skat/Doppelkopf Demo (3.0/1.1)** is a classic 68K Macintosh demo of the
traditional German trick-taking card games **Skat 3.0**, **Doppelkopf 1.1**,
and **Sheepshead**.

Choose a game at startup, deal a hand from the **Game** menu, and bid and play
tricks against strong computer opponents with full-color card artwork.
