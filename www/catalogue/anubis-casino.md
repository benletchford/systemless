---
id: anubis-casino
kind: game
title: Anubis Casino 1.2.0
summary: >-
  Classic 2000 PowerPC Macintosh casino card game suite by Anubis, Inc.
  featuring Baccarat with draggable betting chips, player profiles, and
  hand history tracking.
developer: Anubis, Inc.
publisher: Anubis, Inc.
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 7a4ee2d61
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Anubis Casino 1.2.0
      BinHex archive (casino folder/Anubis Casino) on PowerPC. Dismisses the
      startup splash screen, creates a new gambler profile, dismisses the
      shareware notice, drags a $10 chip onto PLAYER on the Baccarat table,
      and clicks DEAL to deal a full hand (PLAYER 5 with 10♠/5♣ vs BANK 4
      with K♠/4♣) across 770 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8708
runtime:
  executable_path: casino folder/Anubis Casino
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anubis-casino.hqx
    expected_sha256: 12ce770a4c35d43d454b96eb34288e553d7ef490f6bbf01725891e9ba4519744
    expected_size: 828827
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anubis-casino.hqx
    - https://github.com/benletchford/systemless/issues/8708
    license: Shareware
    rights_holder: Anubis, Inc.
    permission: >-
      Freely redistributable classic Macintosh shareware submitted to the
      Info-Mac archives; the in-game About dialog explicitly states "You may
      freely copy and distribute this program, but you may not alter or sell
      it."
    notes: >-
      Original BinHex archive containing casino folder/Anubis Casino (828,827
      bytes, SHA-256
      12ce770a4c35d43d454b96eb34288e553d7ef490f6bbf01725891e9ba4519744).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/anubis-casino/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8708
    rights_holder: Anubis, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Anubis Casino 1.2.0 classic Macintosh application.
    notes: >-
      Content-only 620x435 gameplay capture of Anubis Casino 1.2.0 on PowerPC
      showing a dealt Baccarat hand (PLAYER 5 vs BANK 4) with a $10 chip
      wagered on PLAYER, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anubis-casino.hqx
- https://github.com/benletchford/systemless/issues/8708
---

![Anubis Casino 1.2.0 gameplay](incoming/anubis-casino/screenshot.png)

Step up to the felt in **Anubis Casino 1.2.0** (2000), a classic PowerPC
Macintosh casino card game by **Anubis, Inc.** Create a gambler profile, drag
your chips onto **PLAYER**, **BANK**, or **TIE 9 FOR 1**, and deal hands of
Baccarat against the house.

## Getting Started

- Click the startup splash screen, click **Okay** to create a new gambler
  profile, enter a name, and dismiss the shareware notice to open the
  Baccarat table.
- Drag a chip from the center of the table onto **PLAYER**, **BANK**, or
  **TIE 9 FOR 1**, then click **DEAL** to play a hand.
- Use the **File** and **Baccarat** menus to manage gambler profiles and
  table options.
