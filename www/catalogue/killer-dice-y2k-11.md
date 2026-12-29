---
id: killer-dice-y2k-11
kind: game
title: Killer Dice Y2K 1.1
summary: >-
  Classic 68K Macintosh poker dice game by Shari L. Coxford featuring single,
  double, and triple scorecards, sound effects, and Y2K fortunes for high
  scores.
developer: Shari L. Coxford
publisher: Gypsy's Mac Game Page
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 93d50062a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged killer-dice-y2k-11.hqx
      archive on classic 68K. Boots cleanly through the title transition to
      player setup, starts a Single Game on clicking Play, rolls five dice,
      holds two 5s via checkboxes, rerolls the remaining dice (2/3), and scores
      10 points in Fives while advancing the turn to the next player across 835
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8913
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/killer-dice-y2k-11.hqx
    expected_sha256: 8719826c644ad3026b3f9c10773a17dc298522564898b2687bb8c84752c812dc
    expected_size: 996954
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/killer-dice-y2k-11.hqx
    - https://github.com/benletchford/systemless/issues/8913
    license: Shareware (submitted to Info-Mac)
    rights_holder: Shari L. Coxford
    permission: >-
      Submitted by the author (gypsy@stsi.net) to the Info-Mac archive as $10
      shareware.
    notes: >-
      Original BinHex archive killer-dice-y2k-11.hqx (996,954 bytes, SHA-256
      8719826c644ad3026b3f9c10773a17dc298522564898b2687bb8c84752c812dc),
      containing the 68K standalone Killer Dice Y2K 1.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/killer-dice-y2k-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8913
    license: Shareware (submitted to Info-Mac)
    rights_holder: Shari L. Coxford
    permission: >-
      Captured from the unchanged killer-dice-y2k-11.hqx archive running in
      Systemless.
---

![Killer Dice Y2K 1.1 gameplay](incoming/killer-dice-y2k-11/screenshot.png)

**Killer Dice Y2K 1.1** is a classic 68K Macintosh poker dice game by Shari L.
Coxford (Gypsy's Mac Game Page). Choose a single, double, or triple game for up
to four players, hold dice between rolls to fill out upper and lower scorecard
categories, and earn high scores to receive a Y2K fortune.
