---
id: shanghai-demo
kind: game
title: "Shanghai Demo 2.0"
summary: >-
  Classic 1989 Macintosh 68K color Mahjong solitaire game demo by Brodie
  Lockard and Activision where players match and remove free pairs of tiles
  from the 144-tile Dragon layout.
developer: Brodie Lockard
publisher: Activision
year: 1989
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
    systemless_version: 51c9d9aa7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged shangdemo.sit StuffIt
      archive on Classic 68K. Verified full-color splash screen, Apple -> About
      dialog, Start A New Game menu launching the 144-tile Mahjong solitaire
      board, selecting a matching pair of 1 of Dots tiles to enable the Remove
      button, and clicking Remove to clear both tiles and decrement Tiles
      remaining from 144 to 142 across 278 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9795
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/shangdemo.sit
    expected_sha256: 87c788221b64e21e54d235a9d9b5f32abee7e6f05b95413d3286d1167a19536e
    expected_size: 386506
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/shangdemo.sit
    - https://github.com/benletchford/systemless/issues/9795
    license: Freeware
    rights_holder: Activision, Inc.
    permission: >-
      Official Demonstration Version 2.0 by Activision, Inc. (Copyright 1986,
      1989) distributed through classic Macintosh demo archives.
    notes: >-
      Original StuffIt archive shangdemo.sit (386,506 bytes, SHA-256
      87c788221b64e21e54d235a9d9b5f32abee7e6f05b95413d3286d1167a19536e)
      containing Shanghai Demonstration Version 2.0 and its Shanghai Sounds
      folder.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/shanghai-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9795
    license: Freeware
    rights_holder: Activision, Inc.
    permission: >-
      Captured from the unchanged shangdemo.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      640-by-441 content-only screenshot of Shanghai Demo 2.0 running on
      Classic 68K after matching and removing a pair of 1 of Dots tiles,
      showing the 142 remaining color Mahjong tiles on the Dragon layout.
---

![Shanghai Demo 2.0 gameplay screenshot showing the color Mahjong solitaire board with 142 tiles remaining](incoming/shanghai-demo/screenshot.png)

*Shanghai Demo 2.0* is the 1989 Classic 68K Macintosh Demonstration Version of
Brodie Lockard and Activision's landmark Mahjong solitaire game. Players clear
the five-layer Dragon formation of 144 richly illustrated tiles by selecting
and removing matching pairs of free tiles.
