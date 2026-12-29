---
id: joshs-apple-game
kind: game
title: "Josh's Apple Game 1.0.1"
summary: >-
  Charming 1998 classic Macintosh freeware arcade game by Eric Long where you
  guide Josh the dog back and forth with the mouse to catch falling red, green,
  and golden apples in his basket.
developer: "Eric Long"
publisher: "Eric Long"
year: 1998
architectures:
- ppc
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-28"
    tester: Catalogue maintainer
    systemless_version: 2ebc171a9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Josh's Apple Game 1.0.1
      BinHex archive (Josh's Apple Game ƒ/Josh's Apple Game 1.0.1) on classic
      68K. Launches directly into the level-selection dialog, starts gameplay
      on click, renders the apple tree, falling apples, and animated dog
      following mouse movement across 275 frontend ticks (875 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9303
  - date: "2026-12-28"
    tester: Catalogue maintainer
    systemless_version: 2ebc171a9
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Josh's Apple Game 1.0.1
      BinHex archive (Josh's Apple Game ƒ/Josh's Apple Game 1.0.1) on PowerPC.
      Switches to 256-color mode on prompt, opens the level-selection dialog,
      starts gameplay, and tracks mouse movement across 370 frontend ticks
      (370 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9303
runtime:
  executable_path: "Josh's Apple Game ƒ/Josh's Apple Game 1.0.1"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/joshs-apple-game.hqx
    expected_sha256: 49cf968e8d6d70ac16a49eb57c2e4606b13b93643fdc83f379d2d8f07dcef00c
    expected_size: 189441
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/joshs-apple-game.hqx
    - https://github.com/benletchford/systemless/issues/9303
    license: Freeware
    rights_holder: "Eric Long"
    permission: >-
      Freely redistributable classic Macintosh freeware arcade game ("Free-ware"
      in the in-app About dialog) submitted directly by the author
      (machappy@pacbell.net) to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Josh's Apple Game 1.0.1 (189,441 bytes,
      SHA-256 49cf968e8d6d70ac16a49eb57c2e4606b13b93643fdc83f379d2d8f07dcef00c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/joshs-apple-game/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9303
    rights_holder: "Eric Long"
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Josh's Apple Game 1.0.1 classic Macintosh application.
    notes: >-
      Content-only 560x400 gameplay capture of Josh's Apple Game 1.0.1 on
      classic 68K showing Josh carrying his basket beneath the apple tree as
      a 10-point golden apple falls, with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/joshs-apple-game.hqx
- https://github.com/benletchford/systemless/issues/9303
---

![Josh's Apple Game 1.0.1 gameplay](incoming/joshs-apple-game/screenshot.png)

Help Josh the little dog gather apples in **Josh's Apple Game 1.0.1** (1998),
a classic Macintosh freeware arcade game by **Eric Long**. Move the mouse to
lead Josh back and forth beneath his apple tree and catch falling fruit before
your baskets run out.

## Scoring & Controls

- Choose **Easier** (turtle) or **Harder** (rabbit) at startup to begin.
- Move the mouse left and right to steer Josh and catch falling apples:
  - **Red apples**: 1 point
  - **Green apples**: 5 points
  - **Golden apples**: 10 points
