---
id: awesome-blackjack-15
kind: game
title: Awesome BlackJack 1.5
summary: >-
  Classic Macintosh 68K casino blackjack game by Bryan C. Arntson featuring 52
  digitized cards, multi-denomination chip betting, insurance, splitting, surrender,
  and a movable pot/bet window.
developer: Bryan C. Arntson
publisher: Bryan C. Arntson
year: 1994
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
    systemless_version: a4039586e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Awesome BlackJack 1.5 BinHex
      archive on Classic 68K at 800x600. Boots cleanly through the splash screen and shoe
      shuffle onto the green felt table, places a $10 bet via the chip dialog, deals a
      hand via Action -> dea(L), hits (H) from 7S+3D to 20 (10D), stands (S), reveals
      the dealer's 8D+KH (18), and pays out two $5 chips over 1,015 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7828
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 302b6e21744d4c331546526c44c182f3050f93bf0d0358a8fef557a8f833c045
    size_bytes: 852283
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/awesome-blackjack-15.hqx
    - https://github.com/benletchford/systemless/issues/7828
    license: Freeware
    rights_holder: Bryan C. Arntson
    permission: >-
      Author-submitted Info-Mac distribution by Bryan C. Arntson
      (python@jhunix.hcf.jhu.edu / BryanJHU@aol.com) on 15 Mar 1994 for public download from the Info-Mac
      archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Awesome BlackJack 1.5
      (852,283 bytes, SHA-256
      302b6e21744d4c331546526c44c182f3050f93bf0d0358a8fef557a8f833c045).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 0458104205933c1c060ec3d9d508036b819314420cf30ba157cad253e2857153
    size_bytes: 42763
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7828
    rights_holder: Bryan C. Arntson
    permission: >-
      Fresh Systemless capture from the freely redistributable Awesome BlackJack 1.5
      Macintosh Info-Mac distribution.
    notes: >-
      600-by-422 content-only Classic 68K gameplay capture showing a winning
      blackjack hand (7S+3D+10D = 20 vs. dealer 8D+KH = 18) with two $5 payout chips on the
      green felt table, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/awesome-blackjack-15.hqx
- https://github.com/benletchford/systemless/issues/7828
---

Awesome BlackJack 1.5 is a classic Macintosh 68K casino blackjack game by Bryan
C. Arntson. Place bets with casino chips, deal from a shuffled shoe of 52
digitized cards, and play with hit, stand, double down, split, insurance, and
surrender rules.

![Awesome BlackJack 1.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/04/0458104205933c1c060ec3d9d508036b819314420cf30ba157cad253e2857153.png)
