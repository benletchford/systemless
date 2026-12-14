---
id: egyptian-solitaire-101
kind: game
title: Egyptian Solitaire 1.0.1
summary: >-
  Classic Macintosh 68K pyramid solitaire card game by Mike and Shari Houser
  (InterStellar Software) where players clear a 28-card pyramid by matching
  cards one rank higher or lower than the discard pile.
developer: Mike and Shari Houser
publisher: InterStellar Software
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 1c67a8ddb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Egyptian Solitaire 1.0.1
      BinHex archive (Egyptian Solitaire) on Classic 68K. Dismisses the
      InterStellar Software welcome dialog via Begin Play to deal the 28-card
      pyramid and 24-card stock pile, draws 2 of Clubs from the stock, plays Ace
      of Hearts and King of Clubs from the pyramid to expose 3 of Spades, and
      reduces the score from 28 to 26 across 264 frontend ticks (864 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7594
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/egyptian-solitaire-101.hqx
    expected_sha256: 530ed73b0802d78520ab2de130700749facf67c0ef67a3a7e4d83451b3ac1303
    expected_size: 47376
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/egyptian-solitaire-101.hqx
    - https://github.com/benletchford/systemless/issues/7594
    license: Shareware
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Shareware submitted to the Info-Mac archive for public redistribution; the
      bundled welcome dialog and Info-Mac abstract explicitly encourage users to
      share the game with all of their friends.
    notes: >-
      Original BinHex-encoded archive containing Egyptian Solitaire 1.0.1 for
      Classic 68K Macintosh (47,376 bytes, SHA-256
      530ed73b0802d78520ab2de130700749facf67c0ef67a3a7e4d83451b3ac1303).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/egyptian-solitaire-101/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7594
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Egyptian
      Solitaire 1.0.1 Macintosh shareware application.
    notes: >-
      402-by-322 content-only Classic 68K gameplay capture showing an active
      Egyptian Solitaire pyramid after drawing 2 of Clubs and playing Ace of
      Hearts and King of Clubs (Score: 26, 23 stock cards remaining), excluding
      the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/egyptian-solitaire-101.hqx
- https://github.com/benletchford/systemless/issues/7594
---

Play **Egyptian Solitaire 1.0.1** (1994), **Mike and Shari Houser's** classic
Macintosh 68K pyramid solitaire card game from **InterStellar Software**. Clear
the 28-card overlapping pyramid by clicking exposed cards that are one rank
higher or one rank lower than the current discard card, turning over cards from
the stock pile when no moves remain.

![Egyptian Solitaire 1.0.1 gameplay](incoming/egyptian-solitaire-101/gameplay.png)

## Getting Started

- Click **Begin Play** on the welcome dialog to deal a new 28-card pyramid.
- Click the red-backed stock pile to turn over the next card onto the discard
  pile.
- Click any exposed pyramid card that is one rank higher or lower than the
  discard card (wrapping between King and Ace) to remove it and lower your score.
- Use **New Deal** or **Replay** at any time to start a fresh game or retry the
  same layout.
