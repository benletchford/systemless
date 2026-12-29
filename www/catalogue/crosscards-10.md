---
id: crosscards-10
kind: game
title: CrossCards 1.0
summary: >-
  1997 Freeverse Software classic Macintosh card and crossword strategy game by
  Andrew Trevorrow blending poker hands with a Scrabble-style multiplier board.
developer: Andrew Trevorrow
publisher: Freeverse Software
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 72efb69f7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged crosscards-10.hqx archive
      on classic 68K (CrossCards 1.0/CrossCards). Verifies booting to the
      splash screen, starting a new game via File -> New Game, entering a player
      name, dragging a pair of 3s onto the center 3 BY CARD multiplier square
      and adjacent square, and clicking DONE to score 12 points (Moves: 1,
      Cards remaining: 49 -> 47) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8551
runtime:
  executable_path: CrossCards 1.0/CrossCards
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crosscards-10.hqx
    expected_sha256: 08944e17dd56e5614c9d0ecb11fb86e7c9dacfb64e44cd28284cfc1d6948e1bc
    expected_size: 2843454
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crosscards-10.hqx
    - https://github.com/benletchford/systemless/issues/8551
    license: Shareware (freely redistributable)
    rights_holder: Andrew Trevorrow / Freeverse Software
    permission: >-
      Submitted directly by Ian Lynch Smith (ian@freeverse.com), Freeverse
      Software, to the Info-Mac archive as $14.95 shareware.
    notes: >-
      Original BinHex archive crosscards-10.hqx (2,843,454 bytes, SHA-256
      08944e17dd56e5614c9d0ecb11fb86e7c9dacfb64e44cd28284cfc1d6948e1bc).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/crosscards-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8551
    license: Shareware (freely redistributable)
    rights_holder: Andrew Trevorrow / Freeverse Software
    permission: >-
      Captured from the unchanged crosscards-10.hqx archive running in
      Systemless.
---

![CrossCards 1.0 gameplay](incoming/crosscards-10/gameplay.png)

**CrossCards 1.0** is a 1997 classic Macintosh card and crossword strategy game
by Andrew Trevorrow, published by Freeverse Software. Up to four human or
computer players (led by court jester Droppa Mapantz) form intersecting poker
hands across a medieval multiplier board, with ten computer skill levels,
customizable rule variations, and multiple board scenarios.
