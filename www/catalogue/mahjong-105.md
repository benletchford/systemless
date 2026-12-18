---
id: mahjong-105
kind: game
title: Mahjong 1.0.5
summary: >-
  Classic 1992 Macintosh 68K four-player Chinese Mahjong tile game by Matti
  Larborn supporting human and computer players with full-color tiles, flower and season
  bonuses, and Chow/Kong/Kang/Tin claim prompts.
developer: Matti Larborn
publisher: Matti Larborn
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: bd4816cdc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mahjong-105.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Boots Mahjong 1.0.5 INT to the color
      splash screen, dismisses the DEMO registration dialog, starts a four-player game
      via File -> New and the Players dialog, reveals Player 1's 14-tile hand alongside
      dealt Flower/Season tiles, and processes tile discards and the
      Pass/Chow/Kong/Kang/Tin claim dialog across 410 frontend ticks (977 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8230
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 376ce10703a13509ecdca1ac75a1efab9202d46ef3618405a7dbd8d8ef1c37de
    size_bytes: 177803
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mahjong-105.hqx
    - https://github.com/benletchford/systemless/issues/8230
    license: Shareware
    rights_holder: Matti Larborn
    permission: >-
      Shareware uploaded directly by the author Matti Larborn (matti@ludd.luth.se) to
      the Info-Mac Archive for public distribution.
    notes: >-
      Original BinHex-encoded archive mahjong-105.hqx (177,803 bytes, SHA-256
      376ce10703a13509ecdca1ac75a1efab9202d46ef3618405a7dbd8d8ef1c37de) containing the 68K
      Mahjong 1.0.5 INT application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 54792e74ae847a15e24902d04144d550d90f87b003c7312115bfaabfc99fa0ae
    size_bytes: 5828
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8230
    license: Shareware
    rights_holder: Matti Larborn
    permission: >-
      Gameplay screenshot captured directly from Mahjong 1.0.5 INT running in
      Systemless and cropped to the game table window.
---

![Mahjong 1.0.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/54/54792e74ae847a15e24902d04144d550d90f87b003c7312115bfaabfc99fa0ae.png)

**Mahjong 1.0.5** is a classic 1992 Macintosh 68K four-player Chinese Mahjong
table game by Matti Larborn. Unlike solitaire tile-matching variants, this is a
full four-player Mahjong implementation with Winds, Dragons, Bamboo, Characters,
Circles, Flowers, and Seasons.

Click the splash screen and choose **DEMO** to enter the game, then select
**File → New** to configure any mix of human and computer opponents. Click your
player button to view your 14-tile hand, click a tile to discard, and respond to
**Pass**, **Chow**, **Kong**, **Kang**, and **Tin** claim prompts as the round
progresses.
