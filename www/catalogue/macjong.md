---
id: macjong
kind: game
title: Macjong 0.20a
summary: >-
  Classic 1990 monochrome Macintosh Japanese Riichi Mahjong freeware game by
  Masatoshi Esaki (Prism), featuring four-player table play against three AI
  opponents with dora indicators and tile discard rivers.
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
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 7fa2effe5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-jong-20.hqx archive
      on classic 68K (Macjong0.20). Verifies booting to the illustrated title
      screen, starting a match via Return (Play), rendering the four-player
      Riichi Mahjong table with dora indicator and 14-tile hand, and
      double-clicking a tile to discard it and advance through all three AI
      opponents' turns to the next draw across 376 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8530
runtime:
  executable_path: Macjong0.20
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
    expected_sha256: 1d716efd665277c2f32715a7cb5acc717bd606448671a4d5c71a6f3f1955bb31
    expected_size: 121930
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
    - https://github.com/benletchford/systemless/issues/8530
    license: Freeware (freely redistributable)
    rights_holder: Masatoshi Esaki
    permission: >-
      Title screen states "Copyright © 1989,1990. All Rights Reserved. This is
      Freeware." Submitted to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex archive mac-jong-20.hqx (121,930 bytes, SHA-256
      1d716efd665277c2f32715a7cb5acc717bd606448671a4d5c71a6f3f1955bb31).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macjong/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8530
    license: Freeware (freely redistributable)
    rights_holder: Masatoshi Esaki
    permission: >-
      Captured from the unchanged mac-jong-20.hqx archive running in
      Systemless.
---

![Macjong 0.20a gameplay](incoming/macjong/gameplay.png)

**Macjong 0.20a** is a 1990 monochrome Macintosh Japanese Riichi Mahjong
freeware game by Masatoshi Esaki (Prism). Players compete against three
computer opponents on a classic four-wind table, selecting and double-clicking
tiles from their hand to discard and advance through each round.
