---
id: pinochle-20
kind: game
title: Pinochle 2.0
summary: >-
  Classic Macintosh 68K double-deck partnership pinochle card game by YOERIC
  Software, featuring color card art, automatic meld calculation, card-tracking
  grid, skill levels, and bidding against computer opponents.
developer: YOERIC Software
publisher: YOERIC Software
year: 1993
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
    systemless_version: aa85be664
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pinochle 2.0 BinHex archive
      on 68K (--prefer-classic-68k). Boots cleanly to the shareware dialog, clicks
      OK to deal a 20-card hand with meld calculation (Us meld 14), completes a
      full bidding round (Them 1 bids 51, Partner bids 52, Them 2 passes, YOU
      pass), and advances to trump selection (Hearts) across 588 frontend ticks
      (1,188 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8133
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/pinochle.hqx
    expected_sha256: 08f30358840aef9bfc3d7d9d9a00abd5683b7a490ac0b6649c0805d78fac08cf
    expected_size: 196684
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/pinochle.hqx
    - https://github.com/benletchford/systemless/issues/8133
    license: Shareware
    rights_holder: YOERIC Software
    permission: >-
      Classic Macintosh shareware distributed via the Info-Mac Archive; the in-app
      startup dialog states "Pinochle 2.0 is shareware. Please send $25 to: YOERIC
      Software, 256 Windy Ridge Road, Chapel Hill, NC 27514."
    notes: >-
      Original BinHex-encoded Compact Pro archive pinochle.hqx (196,684 bytes,
      SHA-256 08f30358840aef9bfc3d7d9d9a00abd5683b7a490ac0b6649c0805d78fac08cf)
      containing Pinochle 2.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pinochle-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8133
    rights_holder: YOERIC Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Pinochle 2.0
      shareware distribution.
---

![Pinochle 2.0 gameplay](incoming/pinochle-20/gameplay.png)

**Pinochle 2.0** is a classic Macintosh double-deck partnership pinochle card
game by YOERIC Software (1993).

Click **OK** on the startup dialog to deal a 20-card hand, bid or pass using the
controls below your hand, and play tricks with your computer partner while
tracking played cards on the built-in suit grid.
