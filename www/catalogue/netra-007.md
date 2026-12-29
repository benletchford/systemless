---
id: netra-007
kind: game
title: "Netra 0.07"
summary: >-
  Classic Macintosh 68K solo and networked two-player Tetris arcade game by
  WindWalkr with metallic 256-color artwork.
developer: WindWalkr
publisher: WindWalkr
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 6e9579881
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged netra-07.hqx archive on
      Classic 68K at 800x600. Boots to the Netra board and New Game dialog,
      starts Solo mode on clicking Solo, accepts Left/Right/Up/Space keyboard
      controls to move, rotate, and drop multiple tetrominoes onto the stack,
      and runs cleanly across 450 frontend ticks (1,044 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9131
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/netra-07.hqx
    expected_sha256: cec55d34c8a8b99096cbcf115cedbb1bdbeb5fc44575f235b563df4da09a92c6
    expected_size: 243677
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/netra-07.hqx
    - https://github.com/benletchford/systemless/issues/9131
    license: Freeware (Info-Mac)
    rights_holder: WindWalkr
    permission: >-
      Classic Macintosh freeware distributed via the Info-Mac Archive with
      intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive netra-07.hqx (243,677 bytes, SHA-256
      cec55d34c8a8b99096cbcf115cedbb1bdbeb5fc44575f235b563df4da09a92c6)
      containing the 68K Macintosh application Netra 0.07.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/netra-007/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9131
    license: Freeware (Info-Mac)
    rights_holder: WindWalkr
    permission: >-
      Captured from the unchanged netra-07.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 480x400 gameplay screenshot of Netra 0.07 in Solo mode
      showing stacked and falling tetrominoes on the dual-well board.
---

**Netra 0.07** is a classic Macintosh 68K falling-block arcade game by
**WindWalkr** (author of MacIRC), distributed via the Info-Mac Archive.

Click **Solo** in the **New Game** dialog to play single-player, using the
arrow keys to move and rotate pieces and **Space** to drop them into place.

![Netra 0.07 gameplay](incoming/netra-007/screenshot.png)
