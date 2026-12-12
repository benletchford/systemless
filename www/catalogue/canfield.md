---
id: canfield
kind: game
title: Canfield 6.0
summary: >-
  Classic Macintosh shareware solitaire game by Michael A. Casteel featuring full
  color cards, multi-player score tracking, and traditional Canfield solitaire
  rules.
developer: Michael A. Casteel
publisher: Michael A. Casteel
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 9907b722d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Canfield 6.0 BinHex/Compact Pro
      archive (Canf6.0 Folder/Canfield 6.0) on Classic 68K. Dismisses the About dialog
      and clicks Play in the Scores window, dealing the full color Canfield table
      (Score 10, 6 of Hearts foundation, Ace of Hearts reserve, and four tableau columns).
      Clicking the stock pile deals three cards to the waste pile (9 of Diamonds, 6 of
      Clubs, King of Spades), and a second click deals three more (6 of Diamonds, 6 of
      Spades, 10 of Clubs) across 385 frontend ticks (985 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7424
runtime:
  executable_path: Canf6.0 Folder/Canfield 6.0
  screen_size:
  - 512
  - 384
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 552224d17a4b4f86bf16e8805c6d20b7e04bd69a6e6357dce8f02c6d47066a70
    size_bytes: 69461
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/canfield-60.hqx
    - https://github.com/benletchford/systemless/issues/7424
    license: Shareware
    rights_holder: Michael A. Casteel
    permission: "Author-submitted shareware in the original Info-Mac distribution (canfield-60.hqx, From: \"Michael A. Casteel\" <mac@unison.com>, 1 January 1995), with the in-game About dialog making the program available for enjoyment with a $10 shareware registration request."
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Canfield 6.0 (69,461
      bytes, SHA-256 552224d17a4b4f86bf16e8805c6d20b7e04bd69a6e6357dce8f02c6d47066a70).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 3623ef8affba520c0c9328e5057e8aa4e0500fb647cf1e048c3416a42bc511e5
    size_bytes: 5233
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7424
    rights_holder: Michael A. Casteel
    permission: >-
      Fresh Systemless capture from the freely redistributable Canfield 6.0 Macintosh
      shareware application.
    notes: >-
      487-by-296 content-only 68K gameplay capture showing the green felt table,
      stock pile, three-card waste fan, reserve pile, foundation row, four tableau columns,
      and score display, excluding the Classic Mac menu bar, window frame, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/canfield-60.hqx
- https://github.com/benletchford/systemless/issues/7424
---

![Canfield 6.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/36/3623ef8affba520c0c9328e5057e8aa4e0500fb647cf1e048c3416a42bc511e5.png)

Play **Canfield 6.0** (1995), **Michael A. Casteel's** classic Macintosh
shareware solitaire game—originally released in 1984 and updated with full color
cards—featuring traditional Canfield solitaire rules and multi-player score
tracking.

## Controls

- **Click stock pile** — Turn three cards from the stock onto the waste pile
- **Drag cards** — Move cards between the waste, reserve, tableau columns, and foundations
- **Scores window** — Manage up to four players and click **Play** to start a new game
