---
id: anubis-casino
kind: game
title: Anubis Casino 1.0.3
summary: "Classic PowerPC Macintosh casino table game collection by Anubis, Inc. featuring seven table games: Baccarat, Blackjack, Caribbean Stud Poker, Casino War, Craps, Pai-Gow Poker, and Roulette."
developer: Anubis, Inc.
publisher: Anubis, Inc.
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: d5983981a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged anubis-casino-103.hqx archive
      on PowerPC (--prefer-powerpc) at 800x600. Dismisses the initial gambler prompt,
      creates a player profile, dismisses the shareware notice, enters the Baccarat
      table, drags a $10 chip onto PLAYER, clicks DEAL, and deals a complete hand (Player
      6H+2H=8 vs Bank 7C+5C=2) across 589 frontend ticks (589 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8357
runtime:
  executable_path: casino folder/Anubis Casino
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 41fe078fb8c662816e3cf56dcedeaa89ffb14196fb90f46c376a68f3efa5c2ab
    size_bytes: 846893
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/anubis-casino-103.hqx
    - https://github.com/benletchford/systemless/issues/8357
    license: Shareware
    rights_holder: Anubis, Inc.
    permission: >-
      Author-submitted classic Macintosh shareware distributed via the Info-Mac
      Archive by Anubis, Inc. (anubisinc@mindspring.com).
    notes: >-
      Original BinHex-encoded archive anubis-casino-103.hqx (846,893 bytes, SHA-256
      41fe078fb8c662816e3cf56dcedeaa89ffb14196fb90f46c376a68f3efa5c2ab) containing
      casino folder/Anubis Casino.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 26320d59c50e035af729d31281374ca2adcabefcce20975c5e9ec028a1efaefb
    size_bytes: 7560
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8357
    license: Shareware
    rights_holder: Anubis, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Anubis Casino 1.0.3
      Info-Mac shareware distribution.
    notes: >-
      PowerPC 620x405 content-only gameplay capture of Anubis Casino 1.0.3 at the
      Baccarat table with a $10 chip on PLAYER and a dealt hand (Player 8 vs Bank 2).
---

![Anubis Casino 1.0.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/26/26320d59c50e035af729d31281374ca2adcabefcce20975c5e9ec028a1efaefb.png)

**Anubis Casino 1.0.3** is a classic PowerPC Macintosh casino table game
collection by **Anubis, Inc.** featuring seven games: Baccarat, Blackjack,
Caribbean Stud Poker, Casino War, Craps, Pai-Gow Poker, and Roulette.

Click **Okay** on startup to create a gambler profile, dismiss the shareware
notice, drag chips onto the table to place bets, and click **DEAL** (or switch
games from the menu bar).
