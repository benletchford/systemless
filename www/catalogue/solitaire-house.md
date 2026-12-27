---
id: solitaire-house
kind: game
title: "Solitaire House 1.0"
summary: >-
  1998 classic Macintosh shareware solitaire collection by Ingemar Ragnemalm
  featuring 30 card games—including Klondike, Spider, Napoleon (FreeCell),
  Montana, Canfield, 40 Thieves, and Pyramid—organized across the rooms of a
  house with multi-step undo, move hints, and built-in rules.
developer: "Ingemar Ragnemalm"
publisher: "Ingemar Ragnemalm"
year: 1998
architectures:
- ppc
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-28"
    tester: Catalogue maintainer
    systemless_version: fcdb601cf
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Solitaire House 1.0
      BinHex archive (Solitaire House 1.0/Solitaire House (fat)) on classic
      68K. Dismisses the shareware reminder, creates a player profile, enters
      the six-room house view, launches Klondike, deals from the stock pile,
      and drags the Ace of Diamonds to the foundation pile (auto-flipping the
      underlying card) across 807 frontend ticks (1,383 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9305
  - date: "2026-12-28"
    tester: Catalogue maintainer
    systemless_version: fcdb601cf
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Solitaire House 1.0
      BinHex archive (Solitaire House 1.0/Solitaire House (fat)) on PowerPC.
      Dismisses the shareware reminder, creates a player profile, enters the
      house, launches Klondike, and deals from the stock pile across 807
      frontend ticks (784 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9305
runtime:
  executable_path: "Solitaire House 1.0/Solitaire House (fat)"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/solitaire-house-10.hqx
    expected_sha256: 467eef42195cbedc8ee97b848a1d8178195b741fdb42b871424043b0057343ac
    expected_size: 1492393
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/solitaire-house-10.hqx
    - https://github.com/benletchford/systemless/issues/9305
    license: Shareware
    rights_holder: "Ingemar Ragnemalm"
    permission: >-
      Freely distributable classic Macintosh shareware ($20) submitted directly
      by the author (ingemar@lysator.liu.se) to the Info-Mac archives
      (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Solitaire House 1.0 (1,492,393 bytes,
      SHA-256 467eef42195cbedc8ee97b848a1d8178195b741fdb42b871424043b0057343ac).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/solitaire-house/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9305
    rights_holder: "Ingemar Ragnemalm"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Solitaire House 1.0 classic Macintosh application.
    notes: >-
      Content-only 800x580 gameplay capture of Solitaire House 1.0 on classic
      68K showing an active Klondike deal after dealing from the stock pile and
      moving the Ace of Diamonds to the foundation, with no Classic Mac menu
      bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/solitaire-house-10.hqx
- https://github.com/benletchford/systemless/issues/9305
---

**Solitaire House 1.0** is a 1998 classic Macintosh shareware solitaire
collection by Ingemar Ragnemalm. It includes 30 solitaire variants—among them
Klondike, Spider, Napoleon (FreeCell), Montana, Canfield, 40 Thieves, and
Pyramid—arranged inside the rooms of a house so you can organize your favorite
games by room.

![Solitaire House 1.0 Klondike gameplay](incoming/solitaire-house/screenshot.png)

Features include multi-step undo and redo, legal-move highlighting, built-in
rules for every game, individual player profiles, and five card sizes.
