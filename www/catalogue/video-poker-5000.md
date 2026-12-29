---
id: video-poker-5000
kind: game
title: "Video Poker 5000"
summary: >-
  2001 classic Macintosh PowerPC shareware video poker game by Harry Sloan
  (Slovis Software) featuring Jacks or Better payouts, large and small card
  decks, multi-player tracking, and the Bank of Slovis.
developer: "Harry Sloan"
publisher: "Slovis Software"
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 53c626520
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Video Poker 5000 BinHex
      archive (Video Poker 5000/Video Poker 5000) on PowerPC. Dismisses the
      shareware dialog (Not Yet), accepts the display options dialog (Okay),
      advances past the Slovis Software splash screen to the main poker
      machine, adds a player, places a bet (MAX BET), deals a 5-card hand
      (DEAL), holds a card (HOLD), and draws a new hand (DRAW) across 927
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9430
runtime:
  executable_path: "Video Poker 5000/Video Poker 5000"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/video-poker-5000.hqx
    expected_sha256: 4a9ea10c440b4fe40ee1d497e4a2e80c97ef3a9473b84f425b2ffc662a658346
    expected_size: 1631413
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/video-poker-5000.hqx
    - https://github.com/benletchford/systemless/issues/9430
    license: Shareware
    rights_holder: "Harry Sloan / Slovis Software"
    permission: >-
      Freely redistributable classic Macintosh shareware submitted directly by
      the author Harry Sloan (chris@slovis.com, Slovis Software) to the
      Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Video Poker 5000 (1,631,413 bytes,
      SHA-256 4a9ea10c440b4fe40ee1d497e4a2e80c97ef3a9473b84f425b2ffc662a658346).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/video-poker-5000/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9430
    rights_holder: "Harry Sloan / Slovis Software"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Video Poker 5000 classic Macintosh application.
    notes: >-
      Content-only 608x459 gameplay capture of Video Poker 5000 on PowerPC
      showing a five-card poker hand (Two Pair), Jacks or Better payout table,
      Bank of Slovis controls, and machine buttons, with no Classic Mac menu
      bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/video-poker-5000.hqx
- https://github.com/benletchford/systemless/issues/9430
---

![Video Poker 5000 gameplay](incoming/video-poker-5000/screenshot.png)

Try your luck at the machine in **Video Poker 5000** (2001), a classic
Macintosh PowerPC shareware casino game by **Harry Sloan** (**Slovis
Software**). Featuring classic Jacks or Better payouts up to 250x for a Royal
Flush, selectable large or small card decks, Bank of Slovis deposits and
withdrawals, and tracking for up to four players.

## How to Play

- Click **Not Yet** on the shareware dialog and **Okay** on the display options
  dialog to enter the machine.
- Use **Add** to create a player profile, then click **Done**.
- Click **BET** or **MAX BET**, then **DEAL** to draw five cards.
- Click **HOLD** beneath any cards you want to keep, then click **DRAW** to
  replace the rest and collect your winnings.
