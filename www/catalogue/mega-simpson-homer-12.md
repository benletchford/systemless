---
id: mega-simpson-homer-12
kind: game
title: "MegaSimpsonHomer 1.2"
summary: >-
  Classic 68K Macintosh arcade dungeon-digging game by Stewart Smith (MegaTime)
  where players guide Homer across a brick-and-tile maze to collect donuts while
  dodging roaming nuclear plants.
developer: Stewart Smith (MegaTime)
publisher: MegaTime
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: aefa78bc2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mega-simpson-homer-12.hqx
      BinHex archive on Classic 68K. Verified startup to the MegaTime splash
      screen, clicking to start Level 1 gameplay, keyboard movement across the
      brick-and-tile grid, donut collection, active Nuclear Plant enemy pursuit,
      Lives countdown (10 to 7), and Score update (0 to -50) across 300 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9845
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mega-simpson-homer-12.hqx
    expected_sha256: 42cfbaf39ab7242ad56f9718075a9778f2ad8d9720a0125180ce016024802c2d
    expected_size: 219152
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mega-simpson-homer-12.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9845
    license: Shareware
    rights_holder: Stewart Smith (MegaTime)
    permission: >-
      Freely redistributable shareware submitted directly by author Stewart
      Smith (MegaTime) to the public Info-Mac Macintosh games archive
      (info-mac/game/arc/mega-simpson-homer-12.hqx).
    notes: >-
      Original BinHex archive mega-simpson-homer-12.hqx (219,152 bytes, SHA-256
      42cfbaf39ab7242ad56f9718075a9778f2ad8d9720a0125180ce016024802c2d)
      containing the MegaSimpsonHomer V1.2 application for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mega-simpson-homer-12/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9845
    license: Shareware
    rights_holder: Stewart Smith (MegaTime)
    permission: >-
      Captured from the unchanged mega-simpson-homer-12.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      512-by-342 content-only screenshot of MegaSimpsonHomer 1.2 running on
      Classic 68K during Level 1 gameplay, showing the brick-and-tile maze,
      Homer, a collectible donut, three roaming nuclear plants, and the Lives,
      Score, and Skill HUD.
---

![MegaSimpsonHomer 1.2 gameplay screenshot showing the brick-and-tile maze, Homer, a donut, roaming nuclear plants, and the Lives, Score, and Skill HUD](incoming/mega-simpson-homer-12/screenshot.png)

*MegaSimpsonHomer 1.2* is a 1999 Classic 68K Macintosh arcade dungeon-digging
game by Stewart Smith (MegaTime). Players guide Homer through a full-screen
brick-and-tile maze to collect donuts and clear out roaming nuclear plants
across ten lives, with support for both colour and black-and-white Macintosh
displays.
