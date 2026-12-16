---
id: solitaire-house-10
kind: game
title: Solitaire House 1.0
summary: >-
  Classic Macintosh fat-binary shareware multi-game solitaire suite by Ingemar
  Ragnemalm featuring 30 solitaire games (including Klondike, Spider, Napoleon,
  Montana, Canfield, 40 Thieves, and Pyramid), scalable cards, and a playable house
  floor plan.
developer: Ingemar Ragnemalm
publisher: Info-Mac Archive
year: 1998
architectures:
- 68k
- ppc
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: e42154eba
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Solitaire House 1.0 BinHex
      archive on Classic 68K (--prefer-classic-68k). Dismisses the shareware welcome
      dialog, creates a player profile, enters the Solitaire House floor plan, launches
      Klondike with full diamond-plaid card backs and custom color face cards, and deals
      from the stock pile across 795 frontend ticks (1,367 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8027
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: e42154eba
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Solitaire House 1.0 BinHex
      archive on PowerPC (--prefer-powerpc). Dismisses the shareware welcome dialog,
      creates a player profile, enters the Solitaire House floor plan, launches Klondike, and
      deals from the stock pile across 795 frontend ticks (768 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8027
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 68f87d3ffd0f4db984bd0ee754dbd90e438e276b10d148192fd0cc5c9787312e
    size_bytes: 1492407
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/solitaire-house-10.hqx
    - https://github.com/benletchford/systemless/issues/8027
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Freely redistributable Info-Mac shareware archive submitted directly by author
      Ingemar Ragnemalm ("The game is shareware, $20.").
    notes: >-
      Original BinHex-encoded fat-binary (PowerPC and 68K) Macintosh application for
      Solitaire House 1.0 (1,492,407 bytes, SHA-256
      68f87d3ffd0f4db984bd0ee754dbd90e438e276b10d148192fd0cc5c9787312e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 0965c2fb2bc43938a41e3fb3849d0d3d4579f0a82e4aa57668c17f0925ad26a3
    size_bytes: 16668
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8027
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Fresh Systemless capture from the freely redistributable Solitaire House 1.0
      distribution.
    notes: >-
      800-by-580 content-only Classic 68K gameplay capture showing a dealt Klondike
      tableau with diamond-plaid card backs, custom color honor cards, and a card dealt
      to the waste pile.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/solitaire-house-10.hqx
- https://github.com/benletchford/systemless/issues/8027
---

Solitaire House 1.0 is a classic Macintosh fat-binary shareware multi-game
solitaire suite by Ingemar Ragnemalm featuring 30 solitaire games arranged across
the rooms of a house, including Klondike, Spider, Napoleon (FreeCell), Montana,
Canfield, 40 Thieves, and Pyramid.

![Solitaire House 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/09/0965c2fb2bc43938a41e3fb3849d0d3d4579f0a82e4aa57668c17f0925ad26a3.png)

Click **Not yet** on the shareware dialog, create a player name at the front door,
and enter the house floor plan to double-click any of the 30 solitaire games.
