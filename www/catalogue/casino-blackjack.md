---
id: casino-blackjack
kind: game
title: Casino BlackJack
summary: >-
  Classic Macintosh 68K color casino-style blackjack card game by Scott Sams
  featuring selectable chip wagers, bankroll tracking, Hit Me! and Stay
  controls, and Las Vegas-style table graphics.
developer: Scott Sams
publisher: Scott Sams
year: 1995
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
    systemless_version: "27a834933"
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Casino BlackJack BinHex
      archive (casino-blackjack.hqx, Version 1.2) on Classic 68K. Boots through
      the splash and shareware prompt (Try The Demo) to the 490x328 color
      blackjack table with a $10,000 starting bankroll, wagers $1,000 via PLAY
      (reducing Money Left to $9,000) to deal AS and 2H against the dealer's
      face-down card and KD, clicks Hit Me! to draw JS, and clicks Stay to
      reveal the dealer's QS and KD and complete the hand with the play-again
      prompt across 550 frontend ticks (1,150 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7602
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/casino-blackjack.hqx
    expected_sha256: a22e95d75348ef65d11c1d0d95b5ee62cfeea87995038bf4c9a1cea64560217f
    expected_size: 211121
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/casino-blackjack.hqx
    - https://github.com/benletchford/systemless/issues/7602
    license: Shareware
    rights_holder: Scott Sams
    permission: >-
      Author-submitted classic Macintosh shareware demo explicitly uploaded by
      Scott Sams (sbsams@a-o.com) to the Info-Mac archive for public
      redistribution.
    notes: >-
      Original BinHex-encoded archive containing Casino BlackJack 1.2 (Nov 6,
      1995) for Classic 68K Macintosh (211,121 bytes, SHA-256
      a22e95d75348ef65d11c1d0d95b5ee62cfeea87995038bf4c9a1cea64560217f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/casino-blackjack/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7602
    rights_holder: Scott Sams
    permission: >-
      Fresh Systemless capture from the freely redistributable Casino BlackJack
      Macintosh shareware demo.
    notes: >-
      490-by-328 content-only Classic 68K gameplay capture showing Casino
      BlackJack mid-hand after wagering $1,000 (Money Left $9,000) and hitting
      for a third card (AS, 2H, JS) against the dealer's face-down card and KD,
      excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/casino-blackjack.hqx
- https://github.com/benletchford/systemless/issues/7602
---

Play **Casino BlackJack** (1995), **Scott Sams'** classic Macintosh 68K color
blackjack game. Start with a $10,000 bankroll, choose your wager from $1 up to
$1,000,000, and play hands against the dealer with **Hit Me!** and **Stay**.

## Getting Started

- Click **Try The Demo** on the opening shareware dialog to enter the blackjack
  table.
- Choose a wager amount in the **wager** dialog and click **PLAY** to deal.
- Click **Hit Me!** to draw another card or **Stay** to hold your hand and let
  the dealer play.
- After each hand, choose **Yes** to wager and deal the next round.
