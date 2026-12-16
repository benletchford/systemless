---
id: boxcars-casino-10b
kind: game
title: Boxcars Casino 1.0b
summary: >-
  Classic Macintosh 68K casino suite by Jeff T. Rodeo featuring Blackjack,
  Roulette, Craps, Baccarat, Poker, and Slots with a persistent player bank and
  animated neon presentation.
developer: Jeff T. Rodeo
publisher: Jeff T. Rodeo
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 0a7fb71bd
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Boxcars Casino 1.0b BinHex
      archive on Classic 68K at 800x600. Dismisses the shareware dialog, plays the
      animated neon intro wipe, enters the 6-game casino lobby via Let's gamble,
      opens Bank to create a gambler ($10,000 bankroll) and withdraw a $500 stake,
      launches the $5-$500 4-deck Blackjack table, places a $20 chip bet on the felt,
      and deals an active hand (7 of Hearts and 5 of Diamonds against dealer cards)
      across 2,320 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7880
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/boxcars-casino-10b.hqx
    expected_sha256: b78453b5dbb99febef411e0a04a482538ae419f544338be9c33feb23a980103d
    expected_size: 1599096
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/boxcars-casino-10b.hqx
    - https://github.com/benletchford/systemless/issues/7880
    license: Shareware
    rights_holder: Jeff T. Rodeo
    permission: >-
      Author-submitted shareware uploaded to Info-Mac ("Subject: Boxcars Casino 1.0b");
      the in-app shareware screen states "Feel free to make as many copies of this
      program as you like, and distribute it to all your friends, provided you make no
      modification to the program or its manual."
    notes: >-
      Original BinHex-encoded archive of Boxcars Casino 1.0b by Jeff T. Rodeo
      (1,599,096 bytes, SHA-256 b78453b5dbb99febef411e0a04a482538ae419f544338be9c33feb23a980103d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/boxcars-casino-10b/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7880
    rights_holder: Jeff T. Rodeo
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Boxcars Casino
      1.0b distribution.
    notes: >-
      625-by-305 content-only Classic 68K gameplay capture showing an active Blackjack
      hand with a $20 chip bet, 7 of Hearts and 5 of Diamonds dealt to the player, and
      dealer cards on the green felt table, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/boxcars-casino-10b.hqx
- https://github.com/benletchford/systemless/issues/7880
---

Boxcars Casino 1.0b is a classic Macintosh 68K casino game suite by Jeff T. Rodeo.
Manage a bankroll in the Bank and play Blackjack, Roulette, Craps, Baccarat, Poker,
and Slots with animated transitions and sound effects.
