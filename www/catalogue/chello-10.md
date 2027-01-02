---
id: chello-10
kind: game
title: "Chello 1.0"
summary: >-
  1991 classic 68K Macintosh Ataxx-style strategy board game by James Preston,
  featuring 11 built-in 7x7 board layouts, one-player AI with three skill
  levels, and two-player head-to-head play.
developer: James Preston
publisher: James Preston
year: 1991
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
    systemless_version: 55c890b59
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged chello.bin MacBinary
      archive on 68K. Verified startup into the Player Info dialog, opening the
      Chello board window, starting a match via Start Game, cloning pieces for
      both Red and Blue (counts 2 to 3 each), and turn handoff across 280
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9827
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/chello.bin
    expected_sha256: 840bf87a8d27420d8f81ebbc096c35fc6142bda22302f2efc316821624be3d56
    expected_size: 92032
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/chello.bin
    - https://github.com/benletchford/systemless/issues/9827
    license: Shareware
    rights_holder: James Preston
    permission: >-
      Freely redistributable $5 Shareware (Copyright 1990-1991 James Preston)
      distributed via the public funet.fi Macintosh games archive.
    notes: >-
      Original MacBinary archive chello.bin (92,032 bytes, SHA-256
      840bf87a8d27420d8f81ebbc096c35fc6142bda22302f2efc316821624be3d56)
      containing Chello 1.0 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chello-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9827
    license: Shareware
    rights_holder: James Preston
    permission: >-
      Captured from the unchanged chello.bin archive running in Systemless on
      68K.
    notes: >-
      498-by-290 content-only screenshot of Chello 1.0 running on 68K, showing
      an active two-player match on a 7x7 obstacle board with Red and Blue each
      holding 3 pieces and the turn indicator on Red.
---

![Chello 1.0 gameplay screenshot showing an active 7x7 board match with Red and Blue at 3 pieces each](incoming/chello-10/screenshot.png)

*Chello 1.0* is a 1991 classic 68K Macintosh Ataxx-style strategy board game by
James Preston, written in THINK Pascal. Players expand their territory across
11 built-in 7x7 obstacle boards by cloning pieces to adjacent squares or
jumping two spaces to convert neighboring opponent pieces, with both
two-player and three-level AI modes.
