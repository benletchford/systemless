---
id: caribbean-stud-poker
kind: game
title: Caribbean Stud Poker 1.0
summary: >-
  Classic Macintosh freeware casino card game by Tom Rockwell simulating
  Caribbean Stud Poker with ante, bet, fold, and progressive jackpot play.
developer: Tom Rockwell
publisher: Tom Rockwell
year: 1997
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
    systemless_version: 430c02519
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Caribbean Stud Poker 1.0
      BinHex/StuffIt archive (Caribbean Stud Poker 1.0/Caribbean Stud Poker 1.0) on Classic
      68K at 800x600. Places a $10 Ante and $1 progressive Jackpot wager, deals five
      cards to the dealer and player, reveals the player's Pair of 4s, places a $20 Bet,
      and completes the showdown against the dealer's Pair of 3s ("Player wins!",
      bankroll updated to $2029) across 1,030 frontend ticks (1,630 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7418
runtime:
  executable_path: Caribbean Stud Poker 1.0/Caribbean Stud Poker 1.0
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 945abbee0475ec7d5b782dcea21b36b59e9ff119e2c2b8c7ef97707904722023
    size_bytes: 917109
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/caribbean-stud-poker-10.hqx
    - https://github.com/benletchford/systemless/issues/7418
    license: Freeware
    rights_holder: Tom Rockwell
    permission: "Author-submitted freeware in the original Info-Mac distribution (caribbean-stud-poker-10.hqx, From: TJR0868@ritvax.isc.rit.edu, Tom Rockwell)."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Caribbean Stud Poker 1.0
      (917,109 bytes, SHA-256
      945abbee0475ec7d5b782dcea21b36b59e9ff119e2c2b8c7ef97707904722023).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 20a46e452198b8acba16838ba28e36c0e73589662ee50f332a89a0fe78c03c1f
    size_bytes: 38400
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7418
    rights_holder: Tom Rockwell
    permission: >-
      Fresh Systemless capture from the freely redistributable Caribbean Stud Poker
      1.0 Macintosh application.
    notes: >-
      640-by-460 content-only 68K gameplay capture showing the green casino felt
      table, dealer and player five-card hands at showdown ("Player wins!"), progressive
      jackpot display, and updated bankroll, excluding the Classic Mac menu bar and host
      UI.
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/caribbean-stud-poker-10.hqx
- https://github.com/benletchford/systemless/issues/7418
---

![Caribbean Stud Poker 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/20/20a46e452198b8acba16838ba28e36c0e73589662ee50f332a89a0fe78c03c1f.png)

Play **Caribbean Stud Poker 1.0** (1997), **Tom Rockwell's** classic Macintosh
freeware casino card game featuring ante wagering, an optional progressive
jackpot side bet, and head-to-head five-card stud showdowns against the dealer.

## Controls

- **Ante / Done** — Place your ante wager and deal a five-card hand
- **Jackpot** — Opt into the $1 progressive jackpot side bet before dealing
- **Click your cards** — Flip your dealt hand face up to inspect it
- **Bet / Fold** — Double your ante to play the showdown against the dealer, or fold
- **New Hand** — Clear the table and start the next round
