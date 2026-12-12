---
id: blackjack-deluxe
kind: game
title: Blackjack Deluxe 2.4.3
summary: >-
  Award-winning classic Macintosh shareware blackjack game by Ed Trice (Infinite Loop
  Software) featuring multiple casino rule sets, a built-in basic strategy coach,
  card-counting drills, and a trial simulator.
developer: Ed Trice
publisher: Infinite Loop Software
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 87efc1de1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Blackjack Deluxe 2.4.3 BinHex
      archive (Blackjack Deluxe/Blackjack Deluxe 2.4.3) on Classic 68K. Dismisses the
      registration dialog, splash screen, and Distribution Notice window, then clicks
      DEAL to deal a hand (Dealer showing King of Hearts plus hole card; player dealt
      5 of Diamonds and Queen of Diamonds for 15). Clicking Hit draws the 4 of Spades
      (19; 6 cards removed from shoe), and clicking Stand resolves the hand as the
      dealer reveals 9 of Hearts and King of Hearts for a tie across 870 frontend ticks
      (1,450 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7426
runtime:
  executable_path: Blackjack Deluxe/Blackjack Deluxe 2.4.3
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/blackjack-deluxe-243.hqx
    expected_sha256: 3810dfe4569c60a8d5dd9534f77500e35069d67b9c7d91c439114c1edb7bb82d
    expected_size: 1710696
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/blackjack-deluxe-243.hqx
    - https://github.com/benletchford/systemless/issues/7426
    license: Shareware
    rights_holder: Ed Trice / Infinite Loop Software
    permission: >-
      Author-submitted shareware in the original Info-Mac distribution
      (blackjack-deluxe-243.hqx, From: Ed Trice <Ed_Trice@InfiniteLoop.org>, Sent to:
      ftp://macgifts:macgifts@info-mac.org), with the in-game Distribution Notice
      permitting free non-commercial distribution while prohibiting sale or promotional
      bundling.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Blackjack Deluxe 2.4.3 and
      BlackJackManual (1,710,696 bytes, SHA-256
      3810dfe4569c60a8d5dd9534f77500e35069d67b9c7d91c439114c1edb7bb82d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/blackjack-deluxe/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7426
    rights_holder: Ed Trice / Infinite Loop Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Blackjack Deluxe 2.4.3
      Macintosh shareware application.
    notes: >-
      639-by-379 content-only 68K gameplay capture showing the green felt blackjack
      table, dealer King of Hearts and hole card, player three-card hand totaling 19,
      shoe indicator, betting controls, and action toolbar, excluding the Classic Mac
      menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/blackjack-deluxe-243.hqx
- https://github.com/benletchford/systemless/issues/7426
---

![Blackjack Deluxe 2.4.3 gameplay](incoming/blackjack-deluxe/screenshot.png)

Play **Blackjack Deluxe 2.4.3** (2001), **Ed Trice's** classic Macintosh shareware
blackjack game from **Infinite Loop Software**—voted one of the 50 All-Time Best
Macintosh Shareware Games by *MacUser*—featuring multiple casino rule sets, a
built-in basic strategy coach, card-counting tutorials, and a hand simulator.

## Controls

- **Chips & DEAL** — Select your wager with the chip buttons and click **DEAL** to start a hand
- **Toolbar (left)** — Click the pointing hand to **Hit**, the stop sign to **Stand**, or the split/double/insurance icons when available
- **Menus** — Switch casino rules under **Rules**, enable coaching under **Strategy**, or customize players under **Player**
