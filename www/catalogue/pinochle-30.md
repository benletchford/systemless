---
id: pinochle-30
kind: game
title: "Pinochle 3.0"
summary: >-
  Classic Macintosh 68K color partnership Pinochle card game by Eric G. Conger
  (YOERIC Software) supporting both single-deck and double-deck variations with
  bidding, melding, trick play, and a live card-counting grid.
developer: Eric G. Conger
publisher: YOERIC Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 85e6a325d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged pinochle-3.hqx archive on
      Classic 68K at 800x600. Boots cleanly to the YOERIC Software shareware
      dialog, selects Single Deck to deal a 12-card hand with meld indicators,
      completes bidding (Bid 21, Trump Diamonds) and melding (Us 12 / Them 16),
      and enters live trick play with Them 1 leading Ace of Spades and Partner
      playing Jack of Spades while updating the card-counting grid across 1,110
      frontend ticks (1,710 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9113
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/pinochle-3.hqx
    expected_sha256: 3dabb42cc0208eb230a27a17f8990cc5352a18d4329c53c760f52d85b0847ab6
    expected_size: 159522
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/pinochle-3.hqx
    - https://github.com/benletchford/systemless/issues/9113
    license: Shareware (YOERIC Software / Info-Mac)
    rights_holder: Eric G. Conger (YOERIC Software)
    permission: >-
      Author-submitted classic Macintosh shareware card game
      (From: econger@accipiter.com, Eric G. Conger, YOERIC Software)
      distributed via the Info-Mac Archive with non-commercial redistribution
      permitted.
    notes: >-
      Original BinHex-encoded archive pinochle-3.hqx (159,522 bytes, SHA-256
      3dabb42cc0208eb230a27a17f8990cc5352a18d4329c53c760f52d85b0847ab6)
      containing the 68K Macintosh application Pinochle 3.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pinochle-30/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9113
    license: Shareware (YOERIC Software / Info-Mac)
    rights_holder: Eric G. Conger (YOERIC Software)
    permission: >-
      Captured from the unchanged pinochle-3.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 512x342 gameplay screenshot of Pinochle 3.0 in Single Deck
      mode during trick play showing Bid 21, Trump Diamonds, Us/Them meld
      totals, the live card-counting grid, Ace and Jack of Spades on the table,
      and the player's 12-card hand.
---

**Pinochle 3.0** is a classic Macintosh partnership Pinochle card game by
**Eric G. Conger (YOERIC Software)**, submitted to the Info-Mac Archive.

Play both single-deck and double-deck Pinochle against computer opponents with
configurable skill levels, bidding, melding, trick play, and a live
card-counting grid.

![Pinochle 3.0 gameplay](incoming/pinochle-30/screenshot.png)
