---
id: macjong-020a
kind: game
title: Macjong 0.20a
summary: >-
  Classic 68K Macintosh four-player Japanese Riichi Mahjong freeware game by
  Masatoshi Esaki (Prism) with three computer opponents, dora indicators, and
  wind compass.
developer: Masatoshi Esaki
publisher: Prism
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 608b87467
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Macjong 0.20a BinHex
      archive (Macjong0.20) on 68K. Boots cleanly to the title screen, starts a
      four-player Riichi Mahjong match on Play/Return, renders the table, wind
      compass, dora indicator, and 14-tile hand, and accepts double-click tile
      discards with all three AI opponents taking turns and dealing new tiles
      across 554 frontend ticks (1,154 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8773
runtime:
  executable_path: Macjong0.20
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
    expected_sha256: 1d716efd665277c2f32715a7cb5acc717bd606448671a4d5c71a6f3f1955bb31
    expected_size: 121930
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
    - https://github.com/benletchford/systemless/issues/8773
    license: Freeware
    rights_holder: Masatoshi Esaki
    permission: >-
      Freely redistributable classic Macintosh freeware game ("This is
      Freeware.") distributed in the Info-Mac archives (/info-mac/game/crd/).
    notes: >-
      Original BinHex archive containing Macjong0.20 (121,930 bytes, SHA-256
      1d716efd665277c2f32715a7cb5acc717bd606448671a4d5c71a6f3f1955bb31).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macjong-020a/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8773
    rights_holder: Masatoshi Esaki
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Macjong 0.20a classic Macintosh application.
    notes: >-
      Content-only 514x344 gameplay capture of Macjong 0.20a on 68K showing an
      active four-player Riichi Mahjong hand after two full rounds of tile
      discards and draws, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
- https://github.com/benletchford/systemless/issues/8773
---

![Macjong 0.20a gameplay](incoming/macjong-020a/screenshot.png)

Play classic four-player Japanese Riichi Mahjong in **Macjong 0.20a**, a 1990
68K Macintosh freeware game by **Masatoshi Esaki** (Prism). Compete against
three computer opponents with authentic monochrome tile graphics, dora
indicators, and a wind compass.

## Getting Started

- Press **Return** or click **Play** on the title screen to deal a new match.
- Click a tile in your hand to select it, or **double-click** a tile to discard
  it and advance play around the table.
