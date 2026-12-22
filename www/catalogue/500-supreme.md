---
id: 500-supreme
kind: game
title: 500 Supreme 1.0
summary: >-
  Classic 68K Macintosh implementation of the Australian trick-taking card game
  500 by John McLaughlin, with bidding, Misère, and computer partners and
  opponents.
developer: John McLaughlin
publisher: John McLaughlin
year: 1995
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
    systemless_version: a6e68ee63
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 500 Supreme 1.0 BinHex
      archive (500 Supreme ƒ/500 Supreme 1.0) on 68K. Waits for and dismisses
      the shareware notice via Not Yet, loads card graphics, starts a new rubber
      via Game -> New Rubber, deals a 10-card hand, accepts bidding (Pass),
      runs AI bidding and trick leads, and accepts playing 4♦ to complete the
      first trick and update the trick counter across 1,230 frontend ticks
      (1,797 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8765
runtime:
  executable_path: 500 Supreme ƒ/500 Supreme 1.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    expected_sha256: 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997
    expected_size: 320189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    - https://github.com/benletchford/systemless/issues/8765
    license: Shareware
    rights_holder: John McLaughlin
    permission: >-
      Freely redistributable classic Macintosh shareware game by John
      McLaughlin, author-submitted to the Info-Mac archives
      (/info-mac/game/crd/).
    notes: >-
      Original BinHex archive containing 500 Supreme ƒ/500 Supreme 1.0
      (320,189 bytes, SHA-256
      4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/500-supreme/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8765
    rights_holder: John McLaughlin
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware 500
      Supreme 1.0 classic Macintosh application.
    notes: >-
      Content-only 512x320 gameplay capture of 500 Supreme 1.0 on 68K showing a
      completed four-card diamond trick (5♦, 8♦, 4♦, 6♦), the Us and Them score
      and trick counters, and the player's remaining hand, with no Classic Mac
      menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
- https://github.com/benletchford/systemless/issues/8765
---

![500 Supreme 1.0 gameplay](incoming/500-supreme/screenshot.png)

Play the classic Australian trick-taking card game in **500 Supreme 1.0**, a
1995 68K Macintosh game by **John McLaughlin**. Bid tricks in a trump suit, No
Trumps, or Misère with a computer partner against two computer opponents as you
race to 500 points.

## Getting Started

- Wait a few seconds for the **Not Yet** button on the shareware notice to
  enable, then click it to load the deck.
- Choose **Game -> New Rubber** (`⌘N`) to deal a 10-card hand and open the
  bidding box.
- Click a contract or **Pass** during bidding, then click cards in your hand at
  the bottom of the table to follow suit and win tricks.
