---
id: spoydworks-solitaire-202
kind: game
title: SpoydWorks Solitaire 2.0.2
summary: >-
  Classic Macintosh 68K shareware solitaire collection by Steve Boyd featuring
  eleven card game variations including Klondike, Canfield, Seahaven, Spiderette,
  and Yukon.
developer: Steve Boyd
publisher: Info-Mac Archive
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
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
      BinHex archive on Classic 68K (--prefer-classic-68k). Launches into Klondike,
      drags 3 of Spades onto 4 of Diamonds, flips the exposed column 3 card to 5 of
      Hearts, drags 7 of Spades onto 8 of Diamonds, flips the exposed column 6 card
      to 6 of Hearts, and draws 3 cards from the stock pile (24 to 21 remaining)
      across 193 frontend ticks (793 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8037
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    expected_sha256: 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72
    expected_size: 291654
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/8037
    license: Shareware
    rights_holder: Steve Boyd
    permission: >-
      Freely redistributable Info-Mac shareware distribution posted by author
      Steve Boyd.
    notes: >-
      Original BinHex-encoded archive containing the 68K Macintosh application
      SpoydWorks Solitaire 2.0.2 (291,654 bytes, SHA-256
      6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-202/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8037
    rights_holder: Steve Boyd
    permission: >-
      Fresh Systemless capture from the freely redistributable SpoydWorks
      Solitaire 2.0.2 distribution.
---

**SpoydWorks Solitaire 2.0.2** is a 1995 classic Macintosh shareware solitaire
collection by Steve Boyd.

This Info-Mac release includes eleven playable solitaire variations — Baker's
Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike, Klondike (Headstart),
Napoleon, Seahaven, Spiderette, Will o'the Wisp, and Yukon — along with
selectable card decks and score tracking.

![SpoydWorks Solitaire 2.0.2 gameplay screenshot](incoming/spoydworks-solitaire-202/gameplay.png)
