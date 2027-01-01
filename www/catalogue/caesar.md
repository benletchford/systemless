---
id: caesar
kind: game
title: Caesar 1.0
summary: >-
  Classic 1991 Macintosh 68K Attaxx-style strategy board game by Mark R. Wilkins
  in which players clone or jump pieces across a 6x6 grid to capture adjacent
  opponent pieces.
developer: Mark R. Wilkins
publisher: Mark R. Wilkins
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
    systemless_version: 5e41ca7af
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged caesar.sit archive on
      Classic 68K. Verified rendering the 6x6 board, selecting Caesar -> Start
      Game, placing pieces by clicking adjacent intersections, and receiving AI
      counter-moves across 234 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9777
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/caesar.sit
    expected_sha256: b32bc5c4b01b955380165654f04d3877b2b04fb4758fc49b08db63cf27c4e952
    expected_size: 56320
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/caesar.sit
    - https://github.com/benletchford/systemless/issues/9777
    license: Freeware (unmodified redistribution permitted)
    rights_holder: Mark R. Wilkins
    permission: >-
      The bundled README explicitly states: "All rights are reserved by Mark R.
      Wilkins, unless of course you're Symantec, but please give it to all your
      friends provided you don't change it in any substantial way."
    notes: >-
      Original StuffIt archive caesar.sit (56,320 bytes, SHA-256
      b32bc5c4b01b955380165654f04d3877b2b04fb4758fc49b08db63cf27c4e952)
      containing the Classic 68K Macintosh application Caesar and its README.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/caesar/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9777
    license: Freeware (unmodified redistribution permitted)
    rights_holder: Mark R. Wilkins
    permission: >-
      Captured from the unchanged caesar.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Caesar 1.0 running on Classic 68K after
      starting a game and exchanging opening moves with the computer opponent.
---

![Caesar 1.0 gameplay screenshot showing the 6x6 board after opening moves between black and white pieces](incoming/caesar/screenshot.png)

*Caesar 1.0* is a 1991 Macintosh 68K strategy board game by Mark R. Wilkins,
originally written for Symantec's 1990–1991 THINK programming contest. Players
alternate either cloning a piece to an adjacent vertex or jumping a piece two
spaces to flip neighboring opponent pieces to their own color.
