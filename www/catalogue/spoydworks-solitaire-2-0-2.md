---
id: spoydworks-solitaire-2-0-2
kind: game
title: "SpoydWorks Solitaire 2.0.2"
summary: >-
  Classic 68K Macintosh shareware solitaire collection featuring eleven
  variations including Klondike, Canfield, Yukon, Spiderette, and Seahaven.
developer: Steve Boyd
publisher: Steve Boyd
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "SW Solitaire/Solitaire"
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: cdc40233a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sw-solitaire-202.hqx
      archive on Classic 68K at 800x600 (SW Solitaire/Solitaire). Boots cleanly
      to the Klondike solitaire table, drags the 3 of Spades onto the 4 of
      Diamonds and flips the exposed column 3 card (5 of Hearts), drags the 7 of
      Spades onto the 8 of Diamonds and flips the exposed column 6 card (6 of
      Hearts), deals 3 cards from the stock pile (24 to 21), and drags the 2 of
      Hearts from the waste pile onto the 3 of Spades across 515 frontend ticks
      (1,115 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9098
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    expected_sha256: 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72
    expected_size: 291654
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/9098
    license: Shareware (Steve Boyd / Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Author-submitted classic Macintosh shareware solitaire collection
      (From: spoyd@omni.voicenet.com (Steve Boyd)) distributed via the Info-Mac
      Archive.
    notes: >-
      Original BinHex-encoded archive sw-solitaire-202.hqx (291,654 bytes,
      SHA-256 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72)
      containing the Classic 68K application SW Solitaire/Solitaire.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-2-0-2/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9098
    license: Shareware (Steve Boyd / Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Captured from the unchanged sw-solitaire-202.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 358x333 gameplay screenshot of SpoydWorks Solitaire 2.0.2
      showing an active Klondike table with stacked tableau columns, flipped
      cards, stock counter, and dealt waste pile.
---

**SpoydWorks Solitaire 2.0.2** is a classic 68K Macintosh shareware solitaire
collection written by **Steve Boyd** in 1995 and submitted to the Info-Mac
Archive.

The shareware release includes eleven solitaire variations: Baker's Dozen,
Beleaguered Castle, Canfield, Easthaven, Klondike, Klondike (Headstart),
Napolean, Seahaven, Spiderette, Will o'the Wisp, and Yukon.

![SpoydWorks Solitaire 2.0.2 gameplay](incoming/spoydworks-solitaire-2-0-2/screenshot.png)
