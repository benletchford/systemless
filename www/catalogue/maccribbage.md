---
id: maccribbage
kind: game
title: "MacCribbage 0.8.1"
summary: >-
  Classic 1990 Macintosh cribbage card game by Michael T. Houser and Shari M.
  Houser (InterStellar Software) featuring human-vs-Mac play, a classic 121-point
  cribbage pegging board, crib selection, starter cut, and interactive pegging.
developer: Michael T. Houser & Shari M. Houser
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
    systemless_version: 8d7b9ac05
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged macgribbage.sit archive on
      Classic 68K. Verified the InterStellar Software startup dialog, the About
      MacCribbage shareware dialog (dated 7/24/90), dealing six-card hands,
      discarding two cards to the crib, cutting the starter card (5♥), and
      interactive pegging (Mac leads 3♥ for 3, human plays 8♠ for 11, Mac
      responds with 10♥ for 21) across 460 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9713
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/macgribbage.sit
    expected_sha256: b844dc04c938a2b28cb22cf44d3f7555937606561dbdeebf5c736470163be886
    expected_size: 61952
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/macgribbage.sit
    - https://github.com/benletchford/systemless/issues/9713
    license: Shareware
    rights_holder: Michael T. Houser & Shari M. Houser (InterStellar Software)
    permission: >-
      Shareware distribution as stated in the in-app About MacCribbage dialog
      (dated 7/24/90): "This game is ShareWare. To obtain a license and to
      become eligible for updates send $5 to: Michael T. Houser, 535 Meadow
      Lane, Hershey, PA 17033".
    notes: >-
      Original StuffIt archive macgribbage.sit (61,952 bytes, SHA-256
      b844dc04c938a2b28cb22cf44d3f7555937606561dbdeebf5c736470163be886)
      containing the Classic 68K Macintosh application MacCribbage 0.8.1
      (dated 7/24/90, written by Michael T. Houser and Shari M. Houser of
      InterStellar Software).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/maccribbage/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9713
    license: Shareware
    rights_holder: Michael T. Houser & Shari M. Houser (InterStellar Software)
    permission: >-
      Captured from the unchanged macgribbage.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 510x295 screenshot of MacCribbage 0.8.1 running on Classic
      68K during active pegging, showing the 5♥ starter card, Mac's 3♥ and 10♥
      (count 21), the player's 8♠ (count 11), the crib pile, remaining hand
      cards, and the classic cribbage pegging board.
---

![MacCribbage 0.8.1 gameplay screenshot showing active pegging with played cards, starter card, crib pile, count speech bubbles, and cribbage board](incoming/maccribbage/screenshot.png)

*MacCribbage 0.8.1* is a classic 1990 Macintosh implementation of cribbage by
**Michael T. Houser** and **Shari M. Houser** (*InterStellar Software*).

Choose who deals first, select two cards from your six-card hand to send to the
crib, click the deck to turn over the starter card, and double-click cards from
your hand to peg against the Macintosh on the classic cribbage board.
