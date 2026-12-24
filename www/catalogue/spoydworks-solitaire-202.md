---
id: spoydworks-solitaire-202
kind: game
title: SpoydWorks Solitaire 2.0.2
summary: >-
  1995 classic Macintosh solitaire suite by Steve Boyd featuring 11 card game
  variations including Klondike, Canfield, Yukon, Spiderette, and Baker's Dozen.
developer: Steve Boyd
publisher: SpoydWorks
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 5c2ccd0aa
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sw-solitaire-202.hqx
      archive on Classic 68K. Boots cleanly to the Klondike table, deals cards
      from the stock pile (24 to 21), accepts drag-and-drop card moves (7 of
      spades onto 8 of diamonds), and redraws cleanly across 255 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8907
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
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/8907
    license: Shareware (submitted to Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Submitted by Steve Boyd (spoyd@omni.voicenet.com) to the Info-Mac archive
      on 10 June 1995 for public shareware distribution.
    notes: >-
      Original BinHex archive sw-solitaire-202.hqx (291,654 bytes, SHA-256
      6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72),
      containing the Classic 68K SpoydWorks Solitaire 2.0.2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-202/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8907
    license: Shareware (submitted to Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Captured from the unchanged sw-solitaire-202.hqx archive running in
      Systemless.
---

![SpoydWorks Solitaire 2.0.2 gameplay](incoming/spoydworks-solitaire-202/screenshot.png)

**SpoydWorks Solitaire 2.0.2** is a 1995 classic Macintosh shareware solitaire
collection by Steve Boyd. The shareware release includes 11 solitaire
variations—Baker's Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike,
Klondike (Headstart), Napoleon, Seahaven, Spiderette, Will o'the Wisp, and
Yukon—along with selectable card decks and score tracking.
