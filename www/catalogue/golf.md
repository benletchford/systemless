---
id: golf
kind: game
title: Golf 6.0
summary: >-
  Classic Macintosh shareware solitaire game by Michael A. Casteel featuring full
  color cards, multi-player score tracking, and traditional Golf solitaire rules.
developer: Michael A. Casteel
publisher: Michael A. Casteel
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /golf-60
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: f6cc9ffb9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Golf 6.0 BinHex/Compact Pro
      archive (Golf6.0 Folder/Golf 6.0) on Classic 68K. Dismisses the About dialog and
      clicks Play in the Scores window, dealing the full 35-card color tableau (seven
      columns of five cards) with 17 cards in the stock pile. Clicking the stock pile turns
      the 9 of Spades onto the waste pile (stock 16), dragging the 8 of Diamonds from
      column 6 onto the 9 of Spades reduces the tableau count to 34 and uncovers the
      Ace of Spades, and clicking the stock pile again turns the 7 of Hearts (stock 15)
      across 545 frontend ticks (1,145 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7440
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: fd2ac5d96
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged golf-60.hqx archive on classic
      68K (--prefer-classic-68k) at 512x384. Dismisses the About Golf dialog, clicks
      Play in the Scores dialog, completes the 35-card tableau deal, flips three stock
      cards (stock 17 to 14) to reveal the Jack of Diamonds, and drags a three-card chain
      (10 of Hearts, Jack of Spades, 10 of Diamonds) onto the foundation (tableau 35
      to 32) across 808 frontend ticks (1,408 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8173
runtime:
  executable_path: Golf6.0 Folder/Golf 6.0
  screen_size:
  - 512
  - 384
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 13a9ab185ba59bace2f831e786983aa8655a9faefffff962e62e9ae2fd8bc1b7
    size_bytes: 65089
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/golf-60.hqx
    - https://github.com/benletchford/systemless/issues/7440
    - https://github.com/benletchford/systemless/issues/8173
    license: Shareware
    rights_holder: Michael A. Casteel
    permission: 'Author-submitted shareware in the original Info-Mac distribution (golf-60.hqx,
      From: "Michael A. Casteel" <mac@unison.com>, 1 January 1995), with an explicit redistribution
      grant in the in-game About dialog: "This program has been made available for your enjoyment.
      You may freely copy it and give copies away. If you enjoy this game, please send a payment
      of $10 to: Michael A. Casteel".'
    notes: Original BinHex-encoded Compact Pro archive containing Golf 6.0 (65,089 bytes, SHA-256
      13a9ab185ba59bace2f831e786983aa8655a9faefffff962e62e9ae2fd8bc1b7).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c392ef8df239d99c0b317ce06b9a965041886fb283bad728f85cbc65ffec9501
    size_bytes: 5229
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7440
    rights_holder: Michael A. Casteel
    permission: >-
      Fresh Systemless capture from the freely redistributable Golf 6.0 Macintosh
      shareware application.
    notes: >-
      487-by-296 content-only 68K gameplay capture showing the green felt table,
      seven-column tableau with 34 cards remaining, stock pile (15 cards), and waste fan (9
      of Spades, 8 of Diamonds, 7 of Hearts), excluding the Classic Mac menu bar,
      window title bar, and host UI.
- id: capture-golf-60
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8addcff82c89c997d647f1495bd4be7f58aa4065324bd5b97e07db5f49a22879
    size_bytes: 21737
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8173
    rights_holder: Michael A. Casteel
    permission: Fresh Systemless capture from the freely redistributable Golf 6.0 Info-Mac shareware
      distribution.
    notes: 512-by-384 content-only Classic 68K gameplay capture showing Golf 6.0 mid-hand with
      32 cards remaining on the seven-column tableau, 14 cards in the stock, and a three-card
      chain played onto the foundation.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/golf-60.hqx
- https://github.com/benletchford/systemless/issues/7440
---

![Golf 6.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/c3/c392ef8df239d99c0b317ce06b9a965041886fb283bad728f85cbc65ffec9501.png)

Play **Golf 6.0** (1995), **Michael A. Casteel's** classic Macintosh shareware
solitaire game—originally released in 1984 and updated with full color cards—featuring
traditional Golf solitaire rules and multi-player score tracking.

## Controls

- **Click stock pile** — Turn the next card from the stock onto the waste pile
- **Drag cards** — Drag exposed tableau cards one rank higher or lower onto the top card of the waste pile
- **Scores window** — Manage up to four players and click **Play** to start a new game
