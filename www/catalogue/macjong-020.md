---
id: macjong-020
kind: game
title: Macjong 0.20
summary: >-
  Classic Macintosh 68K four-player Japanese Riichi Mahjong game by Masatoshi
  Esaki (Prism) with crisp 1-bit tile art, wind compass, Dora indicator, and
  three computer opponents.
developer: Masatoshi Esaki (Prism)
publisher: Info-Mac
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9b0c78027
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Macjong 0.20 BinHex archive
      on Classic 68K at 800x600. Boots cleanly to the title dialog, clicks Play
      to enter a 4-player Riichi Mahjong hand, and selects and discards two tiles
      with all three AI opponents drawing and discarding in turn and new tiles
      dealt and sorted into the player's hand across 454 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7891
runtime:
  screen_size:
  - 800
  - 600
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
    - https://github.com/benletchford/systemless/issues/7891
    license: Freeware
    rights_holder: Masatoshi Esaki (Prism)
    permission: >-
      Explicitly released as Freeware on the in-game title screen ("Copyright ©
      1989, 1990. All Rights Reserved. This is Freeware. Masatoshi Esaki") and
      archived on Sumex-Aim / Info-Mac.
    notes: >-
      Original BinHex-encoded StuffIt archive of Macjong v0.20a (121,930 bytes,
      SHA-256 1d716efd665277c2f32715a7cb5acc717bd606448671a4d5c71a6f3f1955bb31).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macjong-020/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7891
    rights_holder: Masatoshi Esaki (Prism)
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Macjong
      0.20 freeware distribution.
    notes: >-
      514-by-344 content-only Classic 68K gameplay capture showing an active
      four-player Japanese Riichi Mahjong hand with discard rivers, wind compass,
      Dora indicator, and sorted player hand, with no Classic Mac menu bar,
      window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-jong-20.hqx
- https://github.com/benletchford/systemless/issues/7891
---

Macjong 0.20 (`Macjong v0.20a`) is a classic Macintosh 68K four-player Japanese
Riichi Mahjong game by Masatoshi Esaki (Prism). Click a tile twice to select and
discard it while competing against three computer opponents around a crisp 1-bit
table complete with wind compass and Dora indicator.
