---
id: spoydworks-solitaire-202
kind: game
title: SpoydWorks Solitaire 2.0.2
summary: >-
  Classic 68k Macintosh shareware solitaire collection by Steve Boyd featuring
  11 card game variations including Klondike, Canfield, Yukon, Seahaven, and
  Spiderette.
developer: Steve Boyd
publisher: SpoydWorks
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 2f6d85331
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SpoydWorks Solitaire
      2.0.2 BinHex archive on 68k. Boots directly into Klondike, draws three
      cards from the stock pile (reducing stock from 24 to 21), and drags 3♠
      onto 4♦ and 7♠ onto 8♦ across 198 frontend ticks (798 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8801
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
    - https://github.com/benletchford/systemless/issues/8801
    license: Shareware
    rights_holder: Steve Boyd
    permission: >-
      Freely redistributable shareware submitted directly by author Steve Boyd
      (spoyd@omni.voicenet.com) to the Info-Mac archives (/info-mac/game/crd/)
      on 10 June 1995.
    notes: >-
      Original BinHex archive containing SpoydWorks Solitaire 2.0.2 for 68k
      Macintosh (291,654 bytes, SHA-256
      6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72).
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
    - https://github.com/benletchford/systemless/issues/8801
    rights_holder: Steve Boyd
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      release of SpoydWorks Solitaire 2.0.2 classic Macintosh application.
    notes: >-
      Content-only 355x312 gameplay capture of SpoydWorks Solitaire 2.0.2 on
      68k showing a Klondike game in progress after drawing from the stock pile
      and stacking cards on the tableau, with no Classic Mac menu bar or window
      chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
- https://github.com/benletchford/systemless/issues/8801
---

![SpoydWorks Solitaire 2.0.2 gameplay](incoming/spoydworks-solitaire-202/screenshot.png)

Play 11 classic solitaire card games in **SpoydWorks Solitaire 2.0.2**, a 1995
68k Macintosh shareware collection by **Steve Boyd**.

## Included Games

Baker's Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike, Klondike
(Headstart), Napoleon, Seahaven, Spiderette, Will o' the Wisp, and Yukon.

## Getting Started

- Click the stock pile in the upper-left corner to draw cards, and drag cards
  between tableau columns or onto the four suit foundations.
- Open the **Games** menu to switch between any of the 11 included solitaire
  variations, or use **Decks** and **Options** to customize card backs and
  scoring.
