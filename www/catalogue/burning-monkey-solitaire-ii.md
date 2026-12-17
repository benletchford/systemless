---
id: burning-monkey-solitaire-ii
kind: game
title: Burning Monkey Solitaire II
summary: >-
  Classic Macintosh comedy solitaire sequel by Freeverse Software set in a
  lively monkey theater with five card decks and Klondike, Canfield, FreeCell,
  Pyramid, and 52 Pick-Up modes.
developer: Freeverse Software
publisher: Freeverse Software
year: 1999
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
    systemless_version: 251093e81
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged burning-monkey-ii.hqx
      archive on classic 68K (--prefer-classic-68k) at 800x600. Dismisses the
      color-depth advisory dialog (Return), clicks past the title screen into
      Burning Monkey Klondike, dismisses the Welcome To BMS shareware dialog
      (OK), deals 3 cards from the stock pile onto the waste pile, and drags
      the Ace of Spades onto the first foundation pile, revealing the 4 of Clubs
      beneath it across 500 frontend ticks (1,100 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8157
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/burning-monkey-ii.hqx
    expected_sha256: 567f37c45fe2389bf15c43376335bb91ce0fc2b6f58b4f1fb6c66ad4fbe27098
    expected_size: 7273950
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/burning-monkey-ii.hqx
    - https://github.com/benletchford/systemless/issues/8157
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Unchanged original Macintosh BinHex shareware archive of Burning Monkey
      Solitaire II uploaded directly by Colin Lynch Smith of Freeverse Software
      to the Info-Mac Archive for free trial and redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive burning-monkey-ii.hqx (7,273,950
      bytes, SHA-256
      567f37c45fe2389bf15c43376335bb91ce0fc2b6f58b4f1fb6c66ad4fbe27098)
      containing Burning Monkey Solitaire II: Monty Zuma's Revenge!.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/burning-monkey-solitaire-ii/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8157
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Burning Monkey
      Solitaire II Info-Mac shareware distribution.
    notes: >-
      800-by-564 content-only Classic 68K gameplay capture showing Burning
      Monkey Klondike in the monkey theater after dealing from the stock pile
      and moving the Ace of Spades onto the first foundation pile, excluding
      the Classic Mac menu bar and window title bar.
---

![Burning Monkey Solitaire II gameplay](incoming/burning-monkey-solitaire-ii/gameplay.png)

**Burning Monkey Solitaire II: Monty Zuma's Revenge!** is a 1999 Classic
Macintosh comedy solitaire collection by Freeverse Software set inside a
crowded monkey theater complete with balcony hecklers, custom monkey face
cards, and full-color artwork.

Play Klondike, Canfield, FreeCell, Pyramid, and Freeverse's own 52 Pick-Up
across five different card decks, with built-in statistics, replayable deals,
and classic shareware humor throughout.
