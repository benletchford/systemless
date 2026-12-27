---
id: 3d-klondike
kind: game
title: 3D Klondike 1.0a
summary: >-
  Classic 1998 Macintosh comedy Klondike solitaire by Freeverse Software built on
  the Burning Monkey Solitaire engine with a Bondi-blue iMac theater and kibitzing
  audience.
developer: Freeverse Software
publisher: Freeverse Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /3d-klondike-10a
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 7ad332f60
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 3d-klondike-10a.hqx archive on
      classic 68K (--prefer-classic-68k) at 800x600. Clicks "CLICK HERE TO PROCEED!" on
      the title screen, dismisses the shareware registration dialog ("Don't
      Register"), deals 3 cards from the stock pile onto the waste pile (Ace, 2, and 6 of
      Spades), and drags the 6 of Hearts onto the 7 of Clubs, stacking it and revealing the 5
      of Clubs beneath across 526 frontend ticks (1,126 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8161
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: d6c53d84f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 3d-klondike-10a.hqx
      archive on Classic 68K. Boots cleanly to the splash screen, dismisses the
      shareware dialog into the 256-color Klondike solitaire table, deals 3
      cards from the 3DK stock pile, and drags the 5 of Spades onto the 6 of
      Hearts (flipping the face-down tableau card beneath it) across 575
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8884
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 33ea35b1a8300041e86df92a5742e7e0e03dbce00d9a5aaf2d443ecddcdf1992
    size_bytes: 3084856
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/3d-klondike-10a.hqx
    - https://github.com/benletchford/systemless/issues/8161
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-klondike-10a.hqx
    - https://github.com/benletchford/systemless/issues/8884
    license: Shareware
    rights_holder: Freeverse Software
    permission: Unchanged original Macintosh BinHex shareware archive of 3D Klondike 1.0a uploaded
      directly by Colin Lynch Smith of Freeverse Software to the Info-Mac Archive for free trial
      and redistribution.
    notes: Original BinHex-encoded StuffIt archive 3d-klondike-10a.hqx (3,084,856 bytes, SHA-256
      33ea35b1a8300041e86df92a5742e7e0e03dbce00d9a5aaf2d443ecddcdf1992) containing 3D Klondike
      v.1.0a.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: a7c63814b33697afa0a99049c0546cc45b3a801c60d0a965b99b7b1adbdbe71a
    size_bytes: 80166
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8161
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable 3D Klondike 1.0a
      Info-Mac shareware distribution.
    notes: >-
      800-by-564 content-only Classic 68K gameplay capture showing 3D Klondike in the
      Bondi-blue iMac theater after dealing 3 cards from the stock pile and stacking
      the 6 of Hearts onto the 7 of Clubs, excluding the Classic Mac menu bar and window
      title bar.
- id: capture-3d-klondike-10a
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-klondike/3d-klondike-10a.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8884
    license: Shareware (submitted to Info-Mac)
    rights_holder: Freeverse Software
    permission: Captured from the unchanged 3d-klondike-10a.hqx archive running in Systemless.
---

![3D Klondike 1.0a gameplay](https://assets.systemless.org/catalogue/media/sha256/a7/a7c63814b33697afa0a99049c0546cc45b3a801c60d0a965b99b7b1adbdbe71a.png)

**3D Klondike 1.0a** is a 1998 Classic Macintosh comedy Klondike solitaire game
by Freeverse Software, built on the Burning Monkey Solitaire (BMS) engine and
themed around the original Bondi-blue iMac.

Play classic Klondike solitaire in a lively theater while Steve Jobs, Bill Gates,
and a sushi-eating polar bear kibitz from the sidelines.
