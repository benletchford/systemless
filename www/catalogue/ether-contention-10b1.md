---
id: ether-contention-10b1
kind: game
title: Ether Contention 1.0b1
summary: >-
  Classic Macintosh 68K 256-color overhead dogfighting arcade game by Andy
  "Abe Daun" Braasch in which players pilot a Jet or A-10 Warthog against
  enemy aircraft across escalating sectors.
developer: Andy "Abe Daun" Braasch
publisher: Abedaun
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: f6e5c365a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ether-contention-10b1.hqx
      archive on Classic 68K. Verified booting through the Abedaun splash to
      the Ether Contention title and high-score menu, starting a game,
      selecting the Jet vessel, and flying in active 256-color overhead
      dogfighting gameplay with HUD, enemy aircraft, and missile fire across
      705 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9764
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/ether-contention-10b1.hqx
    expected_sha256: b031d834c41174c82dc46b4bdb21b1f4caa2c96f662401ee1c2072eb3411c90a
    expected_size: 589125
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/ether-contention-10b1.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9764
    license: Freeware
    rights_holder: Andy "Abe Daun" Braasch
    permission: >-
      Freeware beta submitted directly by author Andy "Abe Daun" Braasch
      (Abedaun) to the Info-Mac archive for public distribution.
    notes: >-
      Original BinHex archive ether-contention-10b1.hqx (589,125 bytes,
      SHA-256 b031d834c41174c82dc46b4bdb21b1f4caa2c96f662401ee1c2072eb3411c90a)
      containing the Classic 68K Macintosh application Ether Contention 1.0b1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ether-contention-10b1/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9764
    license: Freeware
    rights_holder: Andy "Abe Daun" Braasch
    permission: >-
      Captured from the unchanged ether-contention-10b1.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 640x600 screenshot of Ether Contention 1.0b1 running on
      Classic 68K during active overhead dogfighting with HUD, player jet,
      enemy aircraft, and missiles in flight.
---

![Ether Contention 1.0b1 gameplay screenshot during an overhead dogfight](incoming/ether-contention-10b1/screenshot.png)

*Ether Contention 1.0b1* is a classic 1999 Macintosh 68K 256-color overhead
dogfighting arcade game by Andy "Abe Daun" Braasch. Choose between an agile Jet
or an A-10 Warthog, manage your health, ammo, and nitro boosts, and shoot down
three enemy aircraft per sector to advance.
