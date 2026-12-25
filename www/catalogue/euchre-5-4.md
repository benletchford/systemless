---
id: euchre-5-4
kind: game
title: "Euchre 5.4"
summary: >-
  Classic 68K Macintosh color card game implementing four-player Euchre against
  three computer opponents with trump bidding, going alone, and trick play.
developer: Andrew H. Kim
publisher: Digital Games
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "Euchre 5.4ƒ/Euchre 5.4"
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 5e924de4b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged euchre-54.hqx archive on
      Classic 68K at 800x600 (Euchre 5.4ƒ/Euchre 5.4). Boots to the green card
      table and Deal button, deals five-card hands to all four players with the
      Jack of Diamonds turned up, orders up Diamonds as trump, plays the left
      bower (Jack of Hearts) to complete trick 1, and advances to trick 2 with
      the Ace of Clubs led across 555 frontend ticks (1,150 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9092
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/euchre-54.hqx
    expected_sha256: 780a8e62c3d239c840287ff887b272af7ca06bafd56a5cbdfa0eedd60c7342fe
    expected_size: 109599
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/euchre-54.hqx
    - https://github.com/benletchford/systemless/issues/9092
    license: Shareware (Andrew H. Kim / Info-Mac)
    rights_holder: Andrew H. Kim
    permission: >-
      Author-submitted classic Macintosh shareware card game
      (From: (Andrew H. Kim) andrewk@digitalgames.com) distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive euchre-54.hqx (109,599 bytes, SHA-256
      780a8e62c3d239c840287ff887b272af7ca06bafd56a5cbdfa0eedd60c7342fe)
      containing the Classic 68K application Euchre 5.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/euchre-5-4/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9092
    license: Shareware (Andrew H. Kim / Info-Mac)
    rights_holder: Andrew H. Kim
    permission: >-
      Captured from the unchanged euchre-54.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 508x298 gameplay screenshot of Euchre 5.4 showing the green
      card table, rainbow Euchre banner, trump indicator, played Ace of Clubs,
      and player hand.
---

**Euchre 5.4** is a classic 68K Macintosh shareware card game written by
**Andrew H. Kim** and submitted to the Info-Mac Archive.

Players compete in four-player Euchre against three computer opponents with
color graphics, customizable sounds, trump bidding, and trick play.

![Euchre 5.4 gameplay](incoming/euchre-5-4/screenshot.png)
