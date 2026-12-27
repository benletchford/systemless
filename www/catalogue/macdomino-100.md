---
id: macdomino-100
kind: game
title: MacDomino 1.0.0
summary: >-
  1997 classic Macintosh shareware dominoes game by F. Breukelman featuring
  classic Draw Dominoes against a computer opponent on a green felt table.
developer: F. Breukelman
publisher: F. Breukelman
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /mac-domino-100
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: f5836e49e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-domino.hqx archive
      on classic 68K (MacDomino ƒ/MacDomino). Verifies booting to the green
      felt domino table with opening 5|5 double, selecting and placing
      matching bones (5|6 and 6|4) onto open ends, and Mac AI counter-plays
      (1|5 and 4|4) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8555
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: a6eae2a0b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacDomino 1.0.0 BinHex
      archive on 68K (--prefer-classic-68k). Selects a matching 5|0 domino from
      the player's hand, places it onto the 5|5 starter tile, and verifies the
      Mac opponent responds with 5|1 across 207 frontend ticks (807 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8807
runtime:
  executable_path: MacDomino ƒ/MacDomino
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
    expected_sha256: e7d2c8aa6e2d3368d741631a7a8018af431c29ba5f2871292a77eb4184c7642f
    expected_size: 167789
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
    - https://github.com/benletchford/systemless/issues/8555
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
    - https://github.com/benletchford/systemless/issues/8807
    license: Shareware (freely redistributable)
    rights_holder: F. Breukelman
    permission: Submitted directly by the author F. Breukelman (fb@knoware.nl) to the Info-Mac
      archive with explicit permission to distribute on the Internet and any CD-ROMs.
    notes: Original BinHex archive mac-domino.hqx (167,789 bytes, SHA-256 e7d2c8aa6e2d3368d741631a7a8018af431c29ba5f2871292a77eb4184c7642f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macdomino-100/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8555
    license: Shareware (freely redistributable)
    rights_holder: F. Breukelman
    permission: >-
      Captured from the unchanged mac-domino.hqx archive running in
      Systemless.
- id: capture-mac-domino-100
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macdomino-100/mac-domino-100.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8807
    rights_holder: fb@knoware.nl
    permission: Fresh Systemless capture from the freely redistributable freeware release of MacDomino
      1.0.0 classic Macintosh application.
    notes: Content-only 510x300 gameplay capture of MacDomino 1.0.0 on 68K showing the domino
      chain mid-game after playing a matching tile and receiving the Mac opponent's reply, with
      no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
- https://github.com/benletchford/systemless/issues/8807
---

![MacDomino 1.0.0 gameplay](incoming/macdomino-100/gameplay.png)

**MacDomino 1.0.0** is a 1997 classic Macintosh shareware dominoes game by
F. Breukelman. Play classic Draw Dominoes against the Mac: each player starts
with seven bones from the 28-tile stock, matches open ends on the green felt
table, draws from the stock when blocked, and races to 100 points across
consecutive hands.
