---
id: progression-solitaire
kind: game
title: Progression Solitaire 1.7
summary: >-
  Classic 68K Macintosh solitaire card game by Michael Wolf where players build
  four foundation piles counting by 1, 2, 3, and 4 using four discard slots.
developer: Michael Wolf
publisher: Michael Wolf
year: 1993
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
    systemless_version: 6cb4416a2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Progression Solitaire 1.7
      BinHex archive on Classic 68K. Opens File -> New Game, accepts a player name in the
      Progression v1.7 Solitaire dialog, opens the Progression Card Table, deals cards
      from the deck, drags the 8 of Diamonds onto the By 4 foundation pile (incrementing
      Score to 1), and places a card onto a discard slot across 460 frontend ticks
      (1,020 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7991
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4e4e7a65a25df6a5f972550b4330a3cb3b5f52929816925259bb8f80b9dc6877
    size_bytes: 102570
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/progression-solitaire-17.hqx
    - https://github.com/benletchford/systemless/issues/7991
    license: Freeware
    rights_holder: Michael Wolf
    permission: >-
      Freely redistributable Info-Mac archive submitted directly by author Michael
      Wolf in September 1993.
    notes: >-
      Original BinHex-encoded Macintosh archive for Progression Solitaire 1.7
      (102,570 bytes, SHA-256
      4e4e7a65a25df6a5f972550b4330a3cb3b5f52929816925259bb8f80b9dc6877).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b5674b1ffa082a5740c440fd95683d334541c9febecc22240d435fd09e8a01b4
    size_bytes: 1504
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7991
    rights_holder: Michael Wolf
    permission: >-
      Fresh Systemless capture from the freely redistributable Progression Solitaire
      1.7 distribution.
    notes: "312-by-278 content-only 68K gameplay capture showing the Progression Card Table with 45 cards left, the four By 1 through By 4 foundation piles, an 8 of Clubs in the first discard slot, and Score: 1."
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/progression-solitaire-17.hqx
- https://github.com/benletchford/systemless/issues/7991
---

Progression Solitaire 1.7 is a 1993 classic 68K Macintosh solitaire card game
by Michael Wolf (a Macintosh adaptation of Calculation solitaire).

![Progression Solitaire 1.7 gameplay](https://assets.systemless.org/catalogue/media/sha256/b5/b5674b1ffa082a5740c440fd95683d334541c9febecc22240d435fd09e8a01b4.png)

Choose **File → New Game** (⌘N), enter a 3–10 character player name, and click
**Play Game** to open the Progression Card Table. Click the deck to deal a card,
then drag it onto one of the four foundation piles (**By 1**, **By 2**,
**By 3**, or **By 4**) or onto one of the four discard slots below to plan
ahead.
