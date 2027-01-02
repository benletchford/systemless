---
id: num-fun
kind: game
title: "NumFun"
summary: >-
  Classic 68K Macintosh math and logic game collection by Tony Peterson and Joe
  Hammons, featuring visual arithmetic drills, Skip Counting, Number Guess, and
  Challenge modes.
developer: Tony Peterson and Joe Hammons
publisher: Joe Hammons
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: c060695f6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged num-fun.hqx BinHex
      archive on 68K. Verified startup into the main menu and shareware dialog,
      dismissing Later, entering Addition Game, clicking Begin to generate 8 + 7
      with on-screen jewel counters, selecting 15 to record Correct 1 /
      Attempts 1, and advancing to the next problem (6 + 4) across 466 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9831
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/num-fun.hqx
    expected_sha256: ed8628df339261d4773b91f4e0be0f73c4be0292f03ca2e7e1a5a45b5c8aa83d
    expected_size: 1647733
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/num-fun.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/00game-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9831
    license: Shareware
    rights_holder: Tony Peterson and Joe Hammons
    permission: >-
      Freely redistributable shareware submitted directly by co-author Joe
      Hammons to the public Info-Mac Macintosh games archive.
    notes: >-
      Original BinHex archive num-fun.hqx (1,647,733 bytes, SHA-256
      ed8628df339261d4773b91f4e0be0f73c4be0292f03ca2e7e1a5a45b5c8aa83d)
      containing the standalone NumFun application for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/num-fun/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9831
    license: Shareware
    rights_holder: Tony Peterson and Joe Hammons
    permission: >-
      Captured from the unchanged num-fun.hqx archive running in Systemless on
      68K.
    notes: >-
      640-by-480 content-only screenshot of NumFun running on 68K, showing an
      active Addition Game round with on-screen jewel counters, numeric answer
      buttons, and updated Correct and Attempts score tallies.
---

![NumFun gameplay screenshot showing the Addition Game with jewel counters, number keypad, and score tallies](incoming/num-fun/screenshot.png)

*NumFun* is a classic 68K Macintosh math and logic game collection created by
Tony Peterson and Joe Hammons. It brings together visual arithmetic activities
— including Addition Game, Addition Test, Subtraction Game, Skip Counting, Math
Times, and Division Time — alongside a Number Guess mental-math puzzle and a
Challenge mode.
