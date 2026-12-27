---
id: euchre
kind: game
title: Euchre 5.4
summary: >-
  Classic Macintosh Euchre card game by Andrew H. Kim with three
  computer-controlled opponents, color playing cards, trump bidding, and customizable options.
developer: Andrew H. Kim
publisher: Digital Games
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /euchre-5-4
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: ed61eb8be
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Euchre 5.4 BinHex/StuffIt
      archive (Euchre 5.4ƒ/Euchre 5.4) on Classic 68K at 800x600. Deals a hand to all four
      players, turns up the Jack of Diamonds, orders up Diamonds as trump, sorts the
      player's hand with the Left Bower (Jack of Hearts) first, and plays through the
      first trick across 432 frontend ticks (1032 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7416
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 5e924de4b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged euchre-54.hqx archive on
      Classic 68K at 800x600 (Euchre 5.4ƒ/Euchre 5.4). Boots to the green card
      table and Deal button, deals five-card hands to all four players with the
      Jack of Diamonds turned up, orders up Diamonds as trump, plays the left
      bower (Jack of Hearts) to complete trick 1, and advances to trick 2 with
      the Ace of Clubs led across 555 frontend ticks (1,150 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9092
runtime:
  executable_path: Euchre 5.4ƒ/Euchre 5.4
  screen_size:
  - 512
  - 342
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 780a8e62c3d239c840287ff887b272af7ca06bafd56a5cbdfa0eedd60c7342fe
    size_bytes: 109599
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/euchre-54.hqx
    - https://github.com/benletchford/systemless/issues/7416
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/euchre-54.hqx
    - https://github.com/benletchford/systemless/issues/9092
    license: Shareware (freely redistributable)
    rights_holder: Andrew H. Kim
    permission: 'Author-submitted shareware in the original Info-Mac distribution (euchre-54.hqx,
      From: (Andrew H. Kim) andrewk@digitalgames.com).'
    notes: Original BinHex-encoded StuffIt archive containing Euchre 5.4 (109,599 bytes, SHA-256
      780a8e62c3d239c840287ff887b272af7ca06bafd56a5cbdfa0eedd60c7342fe).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 0e0d92315fda7b7171dc98de1dcca9785c7d106c962bfd213c58553673dcfbaa
    size_bytes: 4616
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7416
    rights_holder: Andrew H. Kim
    permission: >-
      Fresh Systemless capture from the freely redistributable Euchre 5.4 Macintosh
      application.
    notes: >-
      512-by-322 content-only 68K gameplay capture showing the green felt table,
      ordered trump (Diamonds), and active trick play after leading the Left Bower (Jack of
      Hearts), excluding the Classic Mac menu bar and host UI.
- id: capture-euchre-5-4
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/euchre/euchre-5-4.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9092
    license: Shareware (Andrew H. Kim / Info-Mac)
    rights_holder: Andrew H. Kim
    permission: Captured from the unchanged euchre-54.hqx archive running in Systemless on Classic
      68K.
    notes: Content-only 508x298 gameplay screenshot of Euchre 5.4 showing the green card table,
      rainbow Euchre banner, trump indicator, played Ace of Clubs, and player hand.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/euchre-54.hqx
- https://github.com/benletchford/systemless/issues/7416
---

![Euchre 5.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/0e/0e0d92315fda7b7171dc98de1dcca9785c7d106c962bfd213c58553673dcfbaa.png)

Play **Euchre 5.4** (1997), **Andrew H. Kim's** classic Macintosh Euchre card
game featuring three computer-controlled players, color playing cards, trump
bidding, and customizable options.

## Controls

- **Deal** — Deal a new hand of five cards to each player
- **Suit button / Pass / Alone** — Order up the turned-up trump suit, pass, or go alone
- **Click cards** — Lead and follow suit during each trick
- **Play / Hands / Options / Help menus** — Adjust game rules, sound, and display options
