---
id: pinochle-20
kind: game
title: Pinochle 2.0
summary: >-
  Classic Macintosh 68K color double-deck partnership Pinochle card game by Eric
  Conger (YOERIC Software) featuring bidding, melding, trick play, a live
  card-counting grid, and configurable skill levels.
developer: Eric Conger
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
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8ad696172
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pinochle 2.0 BinHex archive
      (pinochle.hqx) on Classic 68K. Dismisses the YOERIC Software shareware dialog via OK
      to deal a 20-card double-deck hand with meld indicators, passes bidding so Them
      2 wins at 54 with Diamonds trump and 38 meld points, dismisses the meld notice,
      and follows the Ace of Clubs lead by playing Ace of Clubs to complete a full
      4-player trick (updating the card-counting grid and advancing Them take from 0 to 3)
      across 1,250 frontend ticks (1,850 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7598
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 08f30358840aef9bfc3d7d9d9a00abd5683b7a490ac0b6649c0805d78fac08cf
    size_bytes: 196684
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/pinochle.hqx
    - https://github.com/benletchford/systemless/issues/7598
    license: Shareware
    rights_holder: Eric Conger (YOERIC Software)
    permission: >-
      Author-submitted shareware explicitly uploaded by Eric Conger
      (conger@rock.concert.net) to the Info-Mac archive on 25 March 1993 for public redistribution.
    notes: >-
      Original BinHex-encoded archive containing Pinochle 2.0 for Classic 68K
      Macintosh (196,684 bytes, SHA-256
      08f30358840aef9bfc3d7d9d9a00abd5683b7a490ac0b6649c0805d78fac08cf).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 469656e86cbeef157c6e2e3f828c815763a0684ce7cfe49b883a770ef5366c3e
    size_bytes: 10526
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7598
    rights_holder: Eric Conger (YOERIC Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Pinochle 2.0 Macintosh
      shareware application.
    notes: >-
      515-by-343 content-only Classic 68K gameplay capture showing Pinochle 2.0
      during active trick play after completing the first trick (Bid 54, Trump Diamonds,
      Them meld 38, take 3, card-counting grid updated), excluding the Classic Mac menu
      bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/pinochle.hqx
- https://github.com/benletchford/systemless/issues/7598
---

Play **Pinochle 2.0** (1993), **Eric Conger's** classic Macintosh 68K color
double-deck partnership Pinochle card game from **YOERIC Software**. Bid with
your partner against two computer opponents, declare trump, score melds, and
play out tricks with an integrated card-counting table and configurable skill
levels.

![Pinochle 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/46/469656e86cbeef157c6e2e3f828c815763a0684ce7cfe49b883a770ef5366c3e.png)

## Getting Started

- Click **OK** on the startup shareware dialog to deal a 20-card double-deck
  Pinochle hand.
- Use the up/down arrows to raise your bid or leave it on **PASS**, then click
  **OK** to submit your bid.
- After bidding and melding finish, click any legal card in your hand to follow
  suit or play trump during trick play.
- Use the **Skill Level** and **Game Options** menus to customize opponent
  strength and house rules.
