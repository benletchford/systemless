---
id: macturnover-122
kind: game
title: MacTurnover 1.2.2
summary: >-
  Classic 68K Macintosh implementation of Othello (Reversi) by John Lindal with
  adjustable computer skill levels, two-player mode, and computer-vs-computer
  play.
developer: John Lindal
publisher: Info-Mac Archive
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: b2074c2d0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacTurnover 1.2.2 BinHex
      archive on Classic 68K (--prefer-classic-68k). Dismisses the shareware
      startup dialog, starts a new game via Control -> New Game, chooses to go
      first, and plays two consecutive Othello turns against the computer AI
      with piece placement, flipping, and AI response across 545 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8064
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-turnover-122.hqx
    expected_sha256: f1d49b53ed34d3211f75b5465e9f527529954392ea257cd2d4d9c5d94560d0fa
    expected_size: 71193
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-turnover-122.hqx
    - https://github.com/benletchford/systemless/issues/8064
    license: Shareware
    rights_holder: John Lindal
    permission: >-
      Freely redistributable shareware submitted by author John Lindal to the
      Info-Mac Archive (October 5, 1992).
    notes: >-
      Original BinHex-encoded self-extracting archive containing the 68K
      MacTurnover 1.2.2 application (71,193 bytes, SHA-256
      f1d49b53ed34d3211f75b5465e9f527529954392ea257cd2d4d9c5d94560d0fa).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macturnover-122/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8064
    rights_holder: John Lindal
    permission: >-
      Fresh Systemless capture from the freely redistributable MacTurnover 1.2.2
      distribution.
---

**MacTurnover 1.2.2** is a classic 68K Macintosh implementation of Othello
(Reversi) by John Lindal, featuring adjustable computer skill levels, two-player
play, and computer-versus-computer mode.

Start a match from **Control → New Game**, choose whether to play first, and
click any legal square on the 8×8 board to outflank and flip your opponent's
discs.
