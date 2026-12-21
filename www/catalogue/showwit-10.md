---
id: showwit-10
kind: game
title: Showwit! 1.0
summary: >-
  Classic Macintosh freeware tile-flipping puzzle game by Patrick C Hew in
  which you click tiles on a 4x4 grid to reveal a hidden picture across more
  than 100 levels.
developer: Patrick C Hew
publisher: Info-Mac Archive
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: b7295570d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged showwit-10.hqx archive on
      Classic 68K. Verifies clean startup into the Showwit! level selector
      window, starting Level 1 ("Easy Does It"), and clicking concealed tiles on
      the 4x4 grid to flip tiles open and closed across 345 frontend ticks (941
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8655
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/showwit-10.hqx
    expected_sha256: 38414fb45512b12baa1bf62691150b0f1ff60c7929fcd35b4b8d5af47007dc83
    expected_size: 1130144
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/showwit-10.hqx
    - https://github.com/benletchford/systemless/issues/8655
    license: Freeware (Info-Mac distribution)
    rights_holder: Patrick C Hew
    permission: >-
      Released as freeware and submitted directly by the author (Patrick C Hew)
      for public distribution via the Info-Mac Archive (game/brd/showwit-10.hqx,
      1996).
    notes: >-
      Original BinHex archive showwit-10.hqx (1,130,144 bytes, SHA-256
      38414fb45512b12baa1bf62691150b0f1ff60c7929fcd35b4b8d5af47007dc83)
      containing the Classic 68K Showwit! 1.0 application and level data.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/showwit-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8655
    license: Freeware (Info-Mac distribution)
    rights_holder: Patrick C Hew
    permission: >-
      Captured from the unchanged showwit-10.hqx archive running in Systemless.
---

![Showwit! 1.0 gameplay](incoming/showwit-10/gameplay.png)

**Showwit! 1.0** is a classic Macintosh freeware puzzle game by Patrick C Hew.
A 4x4 grid of tiles conceals an illustration, and flipping a tile also flips
neighboring tiles according to each level's pattern. Deduce the right sequence
of flips to reveal the full picture across over 100 levels.
