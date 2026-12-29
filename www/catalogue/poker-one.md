---
id: poker-one
kind: game
title: PokerOne 1.0
summary: >-
  Classic 68K Macintosh five-card draw poker game by Yasuhiro Kaizu featuring
  two-, three-, and four-player table modes against computer opponents.
developer: Yasuhiro Kaizu
publisher: Yasuhiro Kaizu
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 4fd0c0d65
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged PokerOne 1.0 BinHex
      archive (PokerOne/PokerOne) on 68K. Dismisses the shareware notice, deals
      five-card hands, holds selected cards, draws and redeals when no player
      holds Jacks or better, opens the betting dialog, accepts Call, reveals
      showdown hands and rankings, updates scores and pot, and deals the next
      hand across 615 frontend ticks (1,215 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8761
runtime:
  executable_path: PokerOne/PokerOne
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/poker-one.hqx
    expected_sha256: 1e84a6a8f7f214e3f14070d026256687a086ae03a9ffddd9ea63862a0a987201
    expected_size: 81577
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/poker-one.hqx
    - https://github.com/benletchford/systemless/issues/8761
    license: Shareware
    rights_holder: Yasuhiro Kaizu
    permission: >-
      Freely redistributable classic Macintosh shareware game by Yasuhiro Kaizu,
      author-submitted to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing PokerOne/PokerOne (81,577 bytes,
      SHA-256
      1e84a6a8f7f214e3f14070d026256687a086ae03a9ffddd9ea63862a0a987201).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poker-one/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8761
    rights_holder: Yasuhiro Kaizu
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      PokerOne 1.0 classic Macintosh application.
    notes: >-
      Content-only 780x545 gameplay capture of PokerOne 1.0 on 68K showing a
      two-player showdown with revealed hands, hand rankings, updated scores,
      pot total, and table mode controls, with no Classic Mac menu bar or host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/poker-one.hqx
- https://github.com/benletchford/systemless/issues/8761
---

![PokerOne 1.0 gameplay](incoming/poker-one/screenshot.png)

Play fast-paced five-card draw poker in **PokerOne 1.0**, a classic 1999 68K
Macintosh card game by **Yasuhiro Kaizu**. Choose between two-, three-, and
four-player tables, hold your best cards, and bet, raise, call, or drop against
computer opponents.

## Getting Started

- Click **OK** to dismiss the unregistered shareware notice and enter the table.
- Click the cards you want to keep so **Held** appears beneath them, then click
  **Next** to draw replacements.
- When prompted to bet, choose **Raise**, **Call**, or **Drop**, then click
  **Start** after the showdown to deal the next hand.
