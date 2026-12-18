---
id: five-hundred-cards-14
kind: game
title: 500 Cards 1.4
summary: >-
  Classic 1995 Macintosh 68K trick-taking card game of 500 for four players in
  two partnerships against computer opponents, featuring picture cards,
  customisable background textures, and a bidding and kitty phase.
developer: Denis A. Birnie
publisher: Info-Mac Archive
year: 1995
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
    systemless_version: 0bb87e2f2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-hundred-cards-14.hqx
      archive on Classic 68K (--prefer-classic-68k) at 800x600. Boots to the
      500 - Cards table, passes the opening bid via Away so the opponents win
      6 Diamonds and lead the Joker, enforces suit-following rules on an illegal
      spade play, and completes a 4-card trick after playing the 10 of Diamonds
      across 432 frontend ticks (1,027 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8202
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-cards-14.hqx
    expected_sha256: 08b775070bf35f8dddf15c07ccb4277dd443ed016420e9a9970ec5c8b6f73eb9
    expected_size: 61673
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-cards-14.hqx
    - https://github.com/benletchford/systemless/issues/8202
    license: Freeware
    rights_holder: Denis A. Birnie
    permission: >-
      Author-submitted postcardware (freeware) uploaded by Denis A. Birnie to
      the Info-Mac Archive on 1 March 1995 for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive five-hundred-cards-14.hqx
      (61,673 bytes, SHA-256
      08b775070bf35f8dddf15c07ccb4277dd443ed016420e9a9970ec5c8b6f73eb9)
      containing 500 Cards v1.4 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/five-hundred-cards-14/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8202
    rights_holder: Denis A. Birnie
    permission: >-
      Fresh Systemless capture from the freely redistributable 500 Cards 1.4
      Info-Mac archive distribution.
    notes: >-
      512-by-302 content-only Classic 68K gameplay capture showing 500 Cards
      v1.4 mid-hand after completing a 4-card trick (Joker, 5 of Spades, 4 of
      Diamonds, and 10 of Diamonds) under a 6 Diamonds contract.
---

**500 Cards 1.4** is a 1995 Classic 68K Macintosh implementation of the
four-player partnership trick-taking card game 500, written by Denis A. Birnie.

![500 Cards 1.4 gameplay](incoming/five-hundred-cards-14/screenshot.png)

Bid for trumps or No Trumps against computer opponents, play out tricks with
full suit-following rules and the Joker, and race to be the first partnership
to reach 500 points.
