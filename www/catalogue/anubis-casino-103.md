---
id: anubis-casino-103
kind: game
title: "Anubis Casino 1.0.3"
summary: >-
  Classic 1999 PowerPC Macintosh casino table-game simulation by Anubis, Inc.
  featuring Baccarat, Blackjack, Caribbean Stud Poker, Casino War, Craps,
  Pai-Gow Poker, and Roulette with customizable chips and player profiles.
developer: "Anubis, Inc."
publisher: "Anubis, Inc."
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 85934812e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (anubis-casino-103.hqx) on PowerPC. Boots cleanly through the splash
      screen, creates a new gambler profile, dismisses the shareware reminder,
      opens the Baccarat table, places a $10 chip bet on Player, and deals a
      hand with zero budget-exhausted frames across 905 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9568
runtime:
  executable_path: "casino folder/Anubis Casino"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/anubis-casino-103.hqx
    expected_sha256: 41fe078fb8c662816e3cf56dcedeaa89ffb14196fb90f46c376a68f3efa5c2ab
    expected_size: 846893
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/anubis-casino-103.hqx
    - https://github.com/benletchford/systemless/issues/9568
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "Anubis, Inc."
    permission: >-
      Shareware release distributed by author Anubis, Inc. through the
      Info-Mac Archive (/info-mac/game/anubis-casino-103.hqx).
    notes: >-
      Original BinHex archive anubis-casino-103.hqx (846,893 bytes, SHA-256
      41fe078fb8c662816e3cf56dcedeaa89ffb14196fb90f46c376a68f3efa5c2ab),
      containing the PowerPC Anubis Casino 1.0.3 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/anubis-casino-103/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9568
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "Anubis, Inc."
    permission: >-
      Fresh Systemless capture from the unchanged anubis-casino-103.hqx archive.
    notes: >-
      Content-only capture of Anubis Casino 1.0.3 on PowerPC showing a dealt
      Baccarat hand with a $10 chip placed on Player.
---

![Anubis Casino 1.0.3 gameplay screenshot showing a dealt Baccarat hand with a $10 chip on Player](incoming/anubis-casino-103/screenshot.png)

*Anubis Casino 1.0.3* (1999) is a classic PowerPC Macintosh casino table-game
simulation by Anubis, Inc. It includes seven casino games — Baccarat,
Blackjack, Caribbean Stud Poker, Casino War, Craps, Pai-Gow Poker, and Roulette
— with per-player profiles, customizable chips, and sound and keyboard options.

## Controls

- Click the splash screen, dismiss the prompt, and create a new gambler profile
  to enter the casino.
- Drag chips onto the betting areas and click **DEAL** (or use the game menus
  and keyboard shortcuts) to play.
