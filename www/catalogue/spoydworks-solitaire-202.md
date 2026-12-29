---
id: spoydworks-solitaire-202
kind: game
title: SpoydWorks Solitaire 2.0.2
summary: >-
  Classic Macintosh 68K shareware solitaire collection by Steve Boyd featuring
  eleven card game variations including Klondike, Canfield, Seahaven, Spiderette, and
  Yukon.
developer: Steve Boyd
publisher: Info-Mac Archive
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /spoydworks-solitaire-2-0-2
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 6c7836d4f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SpoydWorks Solitaire 2.0.2
      BinHex archive on Classic 68K (--prefer-classic-68k). Launches into Klondike, drags 3
      of Spades onto 4 of Diamonds, flips the exposed column 3 card to 5 of Hearts,
      drags 7 of Spades onto 8 of Diamonds, flips the exposed column 6 card to 6 of
      Hearts, and draws 3 cards from the stock pile (24 to 21 remaining) across 193 frontend
      ticks (793 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8037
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
    type: sha256
    sha256: 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72
    size_bytes: 291654
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/8037
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/9098
    license: Shareware
    rights_holder: Steve Boyd
    permission: Freely redistributable Info-Mac shareware distribution posted by author Steve
      Boyd.
    notes: Original BinHex-encoded archive containing the 68K Macintosh application SpoydWorks
      Solitaire 2.0.2 (291,654 bytes, SHA-256 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c18f5dfd27bbb40d51d38c679fd2ad6b5d91a797eb11842ee7b9b71d7b2b40f2
    size_bytes: 2653
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8037
    rights_holder: Steve Boyd
    permission: >-
      Fresh Systemless capture from the freely redistributable SpoydWorks Solitaire
      2.0.2 distribution.
- id: capture-spoydworks-solitaire-2-0-2
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-202/spoydworks-solitaire-2-0-2.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9098
    license: Shareware (Steve Boyd / Info-Mac)
    rights_holder: Steve Boyd
    permission: Captured from the unchanged sw-solitaire-202.hqx archive running in Systemless
      on Classic 68K.
    notes: Content-only 358x333 gameplay screenshot of SpoydWorks Solitaire 2.0.2 showing an active
      Klondike table with stacked tableau columns, flipped cards, stock counter, and dealt waste
      pile.
---

**SpoydWorks Solitaire 2.0.2** is a 1995 classic Macintosh shareware solitaire
collection by Steve Boyd.

This Info-Mac release includes eleven playable solitaire variations — Baker's
Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike, Klondike (Headstart),
Napoleon, Seahaven, Spiderette, Will o'the Wisp, and Yukon — along with
selectable card decks and score tracking.

![SpoydWorks Solitaire 2.0.2 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/c1/c18f5dfd27bbb40d51d38c679fd2ad6b5d91a797eb11842ee7b9b71d7b2b40f2.png)
