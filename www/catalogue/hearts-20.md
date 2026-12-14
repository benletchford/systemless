---
id: hearts-20
kind: game
title: Hearts 2.0
summary: >-
  Classic Macintosh freeware Hearts card game by David Skelly featuring three
  computer opponents, customizable rules, card back designs, and player statistics.
developer: David Skelly
publisher: David Skelly
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 7eb3afa46
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Hearts 2.0 BinHex archive
      (hearts.hqx) on Classic 68K. Boots cleanly (dismissing the initial read-only
      preferences alert), opens About Hearts, deals a 4-player hand via File -> New Game,
      selects and passes 3 cards left to Dave, receives 3 cards, and plays J of clubs
      to complete Trick 1 across 700 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7693
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 2e16873d303725b98638770cd730ab3bfdca500380083968d70aa74be8c0e1ab
    size_bytes: 102336
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/hearts.hqx
    - https://github.com/benletchford/systemless/issues/7693
    license: Freeware
    rights_holder: David Skelly
    permission: >-
      Freeware release submitted directly to the public Info-Mac archive by
      David Skelly ("Hearts 2.0 is the freeware card game for Macintosh by David Skelly").
    notes: >-
      Original BinHex-encoded archive containing the Classic 68K Hearts 2.0
      application (102,336 bytes, SHA-256
      2e16873d303725b98638770cd730ab3bfdca500380083968d70aa74be8c0e1ab).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: aba1a8d6366990eb280fa35f20d21366f4383bd6d29cc24c2b0d9ef6482c0fd3
    size_bytes: 5557
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7693
    rights_holder: David Skelly
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Hearts 2.0
      Macintosh distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing Hearts 2.0
      mid-game during Trick 1 after passing three cards, excluding the Classic Mac
      menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/hearts.hqx
- https://github.com/benletchford/systemless/issues/7693
---

![Hearts 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/ab/aba1a8d6366990eb280fa35f20d21366f4383bd6d29cc24c2b0d9ef6482c0fd3.png)

Hearts 2.0 is a classic Macintosh freeware Hearts card game by David Skelly.
Pass three cards, avoid taking Hearts and the Queen of Spades (or shoot the
moon), and customize house rules, card back designs, and opponent settings.
