---
id: the-fishin-hole-10
kind: game
title: "The Fishin' Hole 1.0"
summary: >-
  Classic 1997 Macintosh fishing simulation by Oops! Entertainment featuring
  3D-rendered lake scenery, lakeside shops, eight species of fish, and ambient
  water sound effects.
developer: "Oops! Entertainment"
publisher: "Oops! Entertainment"
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: ab6811fa0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged The Fishin' Hole v1.0
      BinHex archive (The Fishin' Hole v1.0 ƒ/The Fishin' Hole v1.0) on
      classic 68K. Launches through the 3D-rendered Oops! Entertainment 97
      splash and title screen into the bobber main menu, starts a Practice
      game with Tense controls and Beginner skill, renders the interactive
      3D lake map, and responds to map/shop hotspot clicks across 1,296
      frontend ticks (1,896 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9290
runtime:
  executable_path: "The Fishin' Hole v1.0 ƒ/The Fishin' Hole v1.0"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/the-fishin-hole-10.hqx
    expected_sha256: 5e97224041df7c483b6fef567f5bffdd5c7fa70285edc6cac9c33ea48858ed30
    expected_size: 5304424
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/the-fishin-hole-10.hqx
    - https://github.com/benletchford/systemless/issues/9290
    license: Shareware
    rights_holder: "Oops! Entertainment"
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by
      the author (funkboy@btigate.com) to the Info-Mac archives
      (/info-mac/game/).
    notes: >-
      Original BinHex archive containing The Fishin' Hole v1.0 ƒ/The Fishin'
      Hole v1.0 (5,304,424 bytes, SHA-256
      5e97224041df7c483b6fef567f5bffdd5c7fa70285edc6cac9c33ea48858ed30).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-fishin-hole-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9290
    rights_holder: "Oops! Entertainment"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      The Fishin' Hole 1.0 classic Macintosh application.
    notes: >-
      Content-only 512x342 gameplay capture of The Fishin' Hole 1.0 on
      classic 68K showing the 3D-rendered fishing lake map and shop navigation
      prompt, with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/the-fishin-hole-10.hqx
- https://github.com/benletchford/systemless/issues/9290
---

![The Fishin' Hole 1.0 gameplay](incoming/the-fishin-hole-10/screenshot.png)

Cast your line in **The Fishin' Hole 1.0** (1997), a classic Macintosh
fishing simulation by **Oops! Entertainment**. Explore a 3D-rendered pond
stocked with eight species of fish, visit the lakeside shops for gear, and
choose between **Pro Game** and **Practice** modes with **Tense** or
**Hand-done** casting controls.

## Getting Started

- Click through the opening splash and **Click to continue** title screen to
  reach the bobber main menu.
- Click the **New Game** bobber, pick **Pro Game** or **Practice**, choose
  your control style and skill level, and click a spot on the lake map to
  start fishing.
