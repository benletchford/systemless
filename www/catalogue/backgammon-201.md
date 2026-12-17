---
id: backgammon-201
kind: game
title: Backgammon 2.0.1
summary: >-
  Classic Macintosh 3D perspective black-and-white backgammon game by SoloSoft,
  Inc. (Stephen D. Young, Debra Willrett, and David Young), featuring animated dice
  rolls, drag-and-drop checker movement, a doubling cube, and a computer opponent.
developer: Stephen D. Young, Debra Willrett, and David Young
publisher: SoloSoft, Inc.
year: 1987
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 4604aba0c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Backgammon 2.0.1 BinHex archive
      on 68K (--prefer-classic-68k). Boots cleanly to the About dialog, clicks OK to
      open the 3D perspective black-and-white backgammon board, clicks the dice to
      animate an opening roll of 3 and 2 for White, and drags a white checker from the
      8-point to the 5-point (3 pips) and a second white checker from the 6-point to the
      4-point (2 pips) across 504 frontend ticks (1,104 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8131
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 1d07cbca68d5719b6bebf808df7fc0faa055daa4072fff0848de91f438756b38
    size_bytes: 26430
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/backgammon-201.hqx
    - https://github.com/benletchford/systemless/issues/8131
    license: Freeware
    rights_holder: SoloSoft, Inc.
    permission: >-
      Classic Macintosh freeware distributed via the Info-Mac Archive; the in-app
      About dialog explicitly states "You may copy and distribute this game freely."
    notes: >-
      Original BinHex-encoded archive backgammon-201.hqx (26,430 bytes, SHA-256
      1d07cbca68d5719b6bebf808df7fc0faa055daa4072fff0848de91f438756b38) containing
      Backgammon 2.0.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: edbdbe51cdb55ee3b1689ac8e3891ac010688cfb8911f86fe6f44c97ba143b6f
    size_bytes: 82443
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8131
    rights_holder: SoloSoft, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Backgammon 2.0.1
      distribution.
---

![Backgammon 2.0.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/ed/edbdbe51cdb55ee3b1689ac8e3891ac010688cfb8911f86fe6f44c97ba143b6f.png)

**Backgammon 2.0.1** is a classic Macintosh black-and-white backgammon game by
SoloSoft, Inc. (Stephen D. Young, Debra Willrett, and David Young, 1984–1987).

Click **OK** on the startup dialog to open the 3D perspective board, click the
dice on the right to roll, and drag your white checkers along the points to play
against the computer opponent with full doubling-cube and undo support.
