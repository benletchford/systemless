---
id: maccribbage
kind: game
title: "MacCribbage 0.8.1"
summary: >-
  Classic 1990 Macintosh 68K cribbage card game by Michael T. Houser and
  Shari M. Houser (InterStellar Software) featuring full six-card cribbage
  play, crib discarding, starter cut, pegging, and a 121-hole cribbage board.
developer: Michael T. Houser and Shari M. Houser
publisher: InterStellar Software
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 93cb1234f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged macgribbage.sit StuffIt
      archive on Classic 68K. Verified startup deal-choice dialog (Human Deals
      First / Mac Deals First / Random), Apple -> About dialog showing Version
      0.8.1 (7/24/90) and shareware notice, selecting two cards to send to the
      crib, flipping the starter card from the deck, and pegging through a
      sequence to 31 (Mac 3H, human 8S for 11, Mac 10H for 21, human 10D for
      31) across 530 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9805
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
    - https://github.com/benletchford/systemless/issues/9805
    license: Shareware
    rights_holder: Michael T. Houser and Shari M. Houser (InterStellar Software)
    permission: >-
      Shareware release by Michael T. Houser and Shari M. Houser (InterStellar
      Software); the in-app About dialog states "This game is ShareWare. To
      obtain a license and to become eligible for updates send $5 to: Michael
      T. Houser, 535 Meadow Lane, Hershey, PA 17033."
    notes: >-
      Original MacBinary-wrapped StuffIt archive macgribbage.sit (61,952 bytes,
      SHA-256 b844dc04c938a2b28cb22cf44d3f7555937606561dbdeebf5c736470163be886)
      containing MacCribbage 0.8.1 (7/24/90).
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
    - https://github.com/benletchford/systemless/issues/9805
    license: Shareware
    rights_holder: Michael T. Houser and Shari M. Houser (InterStellar Software)
    permission: >-
      Captured from the unchanged macgribbage.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      510-by-295 content-only screenshot of MacCribbage 0.8.1 running on
      Classic 68K during pegging play, showing the crib, starter card (5 of
      Hearts), played cards totaling 31, remaining hand, and the cribbage peg
      board.
---

![MacCribbage 0.8.1 gameplay screenshot showing active pegging play to 31 and the cribbage board](incoming/maccribbage/screenshot.png)

*MacCribbage 0.8.1* is a 1990 Classic 68K Macintosh shareware implementation of
six-card cribbage by Michael T. Houser and Shari M. Houser (InterStellar
Software). Players choose who deals first, select two cards to discard into the
crib, cut the deck to reveal the starter card, and peg against the Macintosh
across a full 121-hole cribbage board.
