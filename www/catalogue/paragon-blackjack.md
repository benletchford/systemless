---
id: paragon-blackjack
kind: game
title: Paragon Blackjack 2.2.3
summary: >-
  Classic 2001 Macintosh Blackjack game and strategy simulator by TELLIS with
  full casino rules, live bankroll graphing, and keyboard-driven table play.
developer: TELLIS
publisher: TELLIS
year: 2001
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
    systemless_version: 71ed6fe39
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged paragon-blackjack-223.hqx
      archive on classic 68K (--prefer-classic-68k) at 800x600. Clicks past the splash
      screen and shareware notice, presses 1 to enter Play BlackJack, presses D to place a
      $1.00 bet and deal (Player 16 vs Dealer 3), and presses 2 to Stay, resolving the
      hand with Dealer busting at 23 and the player float updating from $99.00 to
      $100.00 across 625 frontend ticks (1,225 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8165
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
    sha256: 34f33c2354b2acc7d9f43cc1f92c788877cc288a2a91cd8eccfa381b856634eb
    size_bytes: 873095
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/paragon-blackjack-223.hqx
    - https://github.com/benletchford/systemless/issues/8165
    license: Shareware
    rights_holder: TELLIS
    permission: >-
      Unchanged original Macintosh BinHex shareware archive of Paragon Blackjack
      2.2.3 from the Info-Mac Archive. The in-app splash screen explicitly grants free
      redistribution of copies in their original unregistered form with all associated
      files included.
    notes: >-
      Original BinHex-encoded StuffIt archive paragon-blackjack-223.hqx (873,095
      bytes, SHA-256 34f33c2354b2acc7d9f43cc1f92c788877cc288a2a91cd8eccfa381b856634eb)
      containing Paragon Blackjack 2.2.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2387c40b2f310c2995c27a280f9904ee66aa4420ca6a8760ccc1f99658096bf2
    size_bytes: 37887
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8165
    rights_holder: TELLIS
    permission: >-
      Fresh Systemless capture from the freely redistributable Paragon Blackjack
      2.2.3 Info-Mac shareware distribution.
    notes: >-
      800-by-600 content-only Classic 68K gameplay capture showing Paragon Blackjack
      after dealing a hand, staying on 16, and winning as the dealer busts at 23 with
      the live bankroll graph visible.
---

![Paragon Blackjack 2.2.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/23/2387c40b2f310c2995c27a280f9904ee66aa4420ca6a8760ccc1f99658096bf2.png)

**Paragon Blackjack 2.2.3** is a 2001 Classic Macintosh Blackjack game and
strategy simulator by TELLIS featuring full casino rules (Hit, Stay, Double
Down, Split Pair, and Insurance) alongside a live bankroll graph.

Place your wager with `D`, adjust stakes with `<` and `>`, and play hands via
the keyboard controls while tracking your session float in real time.
