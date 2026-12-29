---
id: twisted-16
kind: game
title: "Twisted! 1.6"
summary: >-
  1998 classic Macintosh 68K satirical World Builder graphic adventure by Ray
  Dunakin where a Tornado Alley storm chaser is swept into the bizarre Land of
  Ooz.
developer: "Ray Dunakin"
publisher: "Ray Dunakin"
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: cfc93a30c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Twisted! 1.6 BinHex
      archive (Twisted! 1.6) on 68K at 800x600. Boots cleanly into the Ray
      Dunakin presents Twisted! intro; clicking the scene advances through the
      introduction into Tornado Alley with full black-and-white scene artwork
      and text description, and selecting Commands -> Inventory prints the
      player's starting inventory (3 dollars, canteen, food) across 360
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9445
runtime:
  executable_path: "Twisted! 1.6"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/twisted-16.hqx
    expected_sha256: 226f53db5e769850c46918222acaea55c7afff7f753056f26d4f809e911e847a
    expected_size: 1548401
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/twisted-16.hqx
    - https://github.com/benletchford/systemless/issues/9445
    license: Shareware
    rights_holder: "Ray Dunakin"
    permission: >-
      Classic Macintosh shareware by Ray Dunakin (raydunakin@aol.com) submitted
      to the Info-Mac Archive (/info-mac/game/adv/) for public redistribution.
    notes: >-
      Original BinHex archive twisted-16.hqx (1,548,401 bytes, SHA-256
      226f53db5e769850c46918222acaea55c7afff7f753056f26d4f809e911e847a)
      containing Twisted! 1.6 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/twisted-16/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9445
    license: Shareware
    rights_holder: "Ray Dunakin"
    permission: >-
      Fresh Systemless capture from the unchanged Twisted! 1.6 Info-Mac
      shareware distribution.
    notes: >-
      500x299 content-only 68K gameplay capture showing Twisted! 1.6 in Tornado
      Alley with the black-and-white scene artwork, room description, and
      Inventory output.
---

![Twisted! 1.6 gameplay](incoming/twisted-16/screenshot.png)

**Twisted! 1.6** is a 1998 classic Macintosh satirical World Builder graphic
adventure by Ray Dunakin, creator of *Another Fine Mess* and *A Mess O'
Trouble*.

Begin as an amateur storm chaser in Tornado Alley before being swept into the
bizarre Land of Ooz, packed with black-and-white scene artwork, puzzles,
characters, and dry humor.
