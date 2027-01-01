---
id: forty-thieves
kind: game
title: "Forty Thieves 2.0"
summary: >-
  Classic 1990 Macintosh two-deck solitaire card game by Eric Snider (with card
  artwork by Dan Appelquist) featuring ten four-card tableau columns, eight
  suit-ordered foundations, and score and statistics tracking.
developer: Eric Snider
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: fb820f475
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged fortythieves20.sit archive
      on Classic 68K. Verified the automatic 40-card tableau deal across ten
      columns, the About Forty Thieves 2.0 shareware dialog, drawing cards from
      the 64-card stock pile onto the waste pile (64 -> 62), and dragging Q♦
      from column 4 onto K♦ in column 2 across 470 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9709
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/fortythieves20.sit
    expected_sha256: 9a3cd4796e2eb7e1bfa1abd97e0f659c14ac67a7ff2afe35198e5e3e5bae5562
    expected_size: 50528
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/fortythieves20.sit
    - https://github.com/benletchford/systemless/issues/9709
    license: Shareware
    rights_holder: Eric Snider
    permission: >-
      Shareware distribution as stated in the in-app About Forty Thieves 2.0
      dialog: "This program is shareware! You may freely copy it and give copies
      away. If you play this game please send $10 to: Eric Snider, 4941
      Woodcliff Hill Road, West Bloomfield, MI 48033".
    notes: >-
      Original StuffIt archive fortythieves20.sit (50,528 bytes, SHA-256
      9a3cd4796e2eb7e1bfa1abd97e0f659c14ac67a7ff2afe35198e5e3e5bae5562)
      containing the Classic 68K Macintosh application Forty Thieves 2.0
      (dated 3/25/90, written by Eric Snider with card artwork by Dan
      Appelquist).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/forty-thieves/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9709
    license: Shareware
    rights_holder: Eric Snider
    permission: >-
      Captured from the unchanged fortythieves20.sit archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 500x302 screenshot of Forty Thieves 2.0 running on Classic
      68K during active gameplay, showing the ten tableau columns after moving
      Q♦ onto K♦, two cards drawn from the 64-card stock onto the waste pile,
      eight foundation outlines, and live Score and Games statistics.
---

![Forty Thieves 2.0 gameplay screenshot showing ten tableau columns, waste pile, stock counter, foundation outlines, and score display](incoming/forty-thieves/screenshot.png)

*Forty Thieves 2.0* is a classic 1990 Macintosh implementation of the two-deck
solitaire game by **Eric Snider**, with card artwork by **Dan Appelquist**.

Build the eight foundations up by suit from Ace to King while arranging single
exposed tableau cards down in suit. Click the blue stock pile in the lower left
to turn cards onto the waste pile, and drag cards directly between columns or
onto the foundations.
