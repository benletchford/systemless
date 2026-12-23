---
id: 3d-klondike-10a
kind: game
title: 3D Klondike 1.0a
summary: >-
  1998 classic Macintosh Klondike solitaire game by Freeverse Software featuring
  a Bondi-blue iMac theater theme, kibitzing characters including Steve Jobs and
  Bill Gates, and the Burning Monkey Solitaire engine.
developer: Freeverse Software
publisher: Freeverse Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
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
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-klondike-10a.hqx
    expected_sha256: 33ea35b1a8300041e86df92a5742e7e0e03dbce00d9a5aaf2d443ecddcdf1992
    expected_size: 3084856
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/3d-klondike-10a.hqx
    - https://github.com/benletchford/systemless/issues/8884
    license: Shareware (submitted to Info-Mac)
    rights_holder: Freeverse Software
    permission: >-
      Submitted by Freeverse Software (colin@freeverse.com) to the Info-Mac
      archive for public shareware distribution.
    notes: >-
      Original BinHex archive 3d-klondike-10a.hqx (3,084,856 bytes, SHA-256
      33ea35b1a8300041e86df92a5742e7e0e03dbce00d9a5aaf2d443ecddcdf1992),
      containing the fat PowerPC and Classic 68K 3D Klondike v.1.0a application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-klondike-10a/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8884
    license: Shareware (submitted to Info-Mac)
    rights_holder: Freeverse Software
    permission: >-
      Captured from the unchanged 3d-klondike-10a.hqx archive running in
      Systemless.
---

![3D Klondike 1.0a gameplay](incoming/3d-klondike-10a/screenshot.png)

**3D Klondike 1.0a** is a 1998 classic Macintosh Klondike solitaire game by
Freeverse Software, built on the Burning Monkey Solitaire engine with a
Bondi-blue iMac color scheme and animated theater kibitzers.
