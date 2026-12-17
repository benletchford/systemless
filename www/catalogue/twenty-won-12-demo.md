---
id: twenty-won-12-demo
kind: game
title: 20/WON 1.2 Demo
summary: >-
  Classic Macintosh Blackjack training program by David Hirsh featuring a full
  seven-seat table, customizable house rules, basic strategy advice, and card
  counting practice.
developer: David Hirsh
publisher: David Hirsh
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 34c8182bb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 20/WON 1.2 Demo BinHex archive
      on Classic 68K (--prefer-classic-68k). Boots to the Startup dialog, opens the
      seven-seat Blackjack table on Start, accepts Up Arrow bet adjustments ($6 bet from
      $500 bankroll), deals a full table hand, activates player controls (STAND, HIT,
      DOUBLE, SPLIT, SURREND, ADVICE) on the player's turn, and resolves the dealer's
      draw on STAND across 5,382 frontend ticks (5,972 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8095
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 6487c13fd491a3037e78af3468607b1b8283057ace7e403914f806cd1fb08303
    size_bytes: 78991
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/twenty-won-12-demo.hqx
    - https://github.com/benletchford/systemless/issues/8095
    license: Demo
    rights_holder: David Hirsh
    permission: >-
      Freely redistributable demo version submitted directly to the Info-Mac Archive
      by author David Hirsh (dshirsh@telerama.lm.com).
    notes: >-
      Original BinHex-encoded StuffIt archive (78,991 bytes, SHA-256
      6487c13fd491a3037e78af3468607b1b8283057ace7e403914f806cd1fb08303) containing 20/WON 1.2 Demo.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f386c78dc5c73d31fb9049b586b46374d8ca798c5759aa79baff7994921ef97b
    size_bytes: 4306
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8095
    rights_holder: David Hirsh
    permission: >-
      Fresh Systemless capture from the freely redistributable 20/WON 1.2 Demo
      distribution.
---

**20/WON 1.2 Demo** is a classic Macintosh Blackjack training program written by
David Hirsh.

Click **Start** on the opening dialog to enter the seven-seat Blackjack table.
Use the Up and Down Arrow keys to set your wager, click **BET** to deal the
hand, and play using **STAND**, **HIT**, **DOUBLE**, **SPLIT**, **SURREND**,
and on-table **ADVICE** and **COUNT** coaching tools.

![20/WON 1.2 Demo gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/f3/f386c78dc5c73d31fb9049b586b46374d8ca798c5759aa79baff7994921ef97b.png)
