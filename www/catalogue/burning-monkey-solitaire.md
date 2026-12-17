---
id: burning-monkey-solitaire
kind: game
title: Burning Monkey Solitaire 1.0
summary: >-
  Classic 1997 Macintosh comedy Klondike solitaire by Freeverse Software set in
  a simian cinema with kibitzing monkey audience and custom illustrated decks.
developer: Freeverse Software
publisher: Freeverse Software
year: 1997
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
    systemless_version: 71ed6fe39
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged burning-monkey-solitair-sm.hqx
      archive on classic 68K (--prefer-classic-68k) at 800x600. Clicks past the
      Burning Monkey Solitaire splash screen, dismisses the shareware registration
      dialog ("Don't Register"), deals 3 cards from the stock pile onto the waste
      pile (Ace, 2, and 6 of Spades), drags the Ace of Diamonds onto the first
      foundation pile, and drags the Jack of Diamonds onto the Queen of Clubs,
      stacking it and revealing the 4 of Clubs beneath across 545 frontend ticks
      (1,145 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8163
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/burning-monkey-solitair-sm.hqx
    expected_sha256: 0dd56a4163a6a32134caeb7cd80c2882b9ceae2816c79bdc5c53b75c98c8386e
    expected_size: 2120199
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/burning-monkey-solitair-sm.hqx
    - https://github.com/benletchford/systemless/issues/8163
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Unchanged original Macintosh BinHex shareware archive of Burning Monkey
      Solitaire v.1.0 (small) uploaded directly by Ian Lynch Smith of Freeverse
      Software to the Info-Mac Archive for free trial and redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive burning-monkey-solitair-sm.hqx
      (2,120,199 bytes, SHA-256
      0dd56a4163a6a32134caeb7cd80c2882b9ceae2816c79bdc5c53b75c98c8386e)
      containing Burning Monkey Solitaire v.1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/burning-monkey-solitaire/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8163
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Burning Monkey
      Solitaire v.1.0 Info-Mac shareware distribution.
    notes: >-
      800-by-564 content-only Classic 68K gameplay capture showing Burning Monkey
      Solitaire in the simian cinema after dealing 3 cards from the stock pile,
      moving the Ace of Diamonds to the foundation, and stacking the Jack of
      Diamonds onto the Queen of Clubs, excluding the Classic Mac menu bar and
      window title bar.
---

![Burning Monkey Solitaire 1.0 gameplay](incoming/burning-monkey-solitaire/gameplay.png)

**Burning Monkey Solitaire 1.0** is a 1997 Classic Macintosh comedy Klondike
solitaire game by Freeverse Software, set in a simian cinema complete with a
kibitzing monkey audience and custom illustrated playing cards.

Deal cards from the stock pile, build up the four suit foundations, and stack
alternating-color tableau runs while the primates in the theater boxes cheer
and heckle from the sidelines.
