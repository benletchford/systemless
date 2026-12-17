---
id: marienbad-42
kind: game
title: Marienbad 4.2
summary: >-
  Classic 1995 Macintosh matchstick Nim strategy game by David A. Belsley where
  players drag consecutive matches from four rows (7-5-3-1) to force the computer
  opponent to take the last match.
developer: David A. Belsley
publisher: Info-Mac Archive
year: 1995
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
    systemless_version: 6fb12d50a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Marienbad 4.2 BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots through the splash screen to the
      7-5-3-1 matchstick board, accepts a sideways drag on row 1 removing three matches, and
      receives an immediate computer AI response removing row 3 across 525 frontend
      ticks (1,115 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8086
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8044c55ef2a8a1b2752cb9d54c2a01f4202a9b4633778579216ea31b545abf25
    size_bytes: 18413
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/marienbad-42.hqx
    - https://github.com/benletchford/systemless/issues/8086
    license: Shareware
    rights_holder: David A. Belsley
    permission: >-
      Freely redistributable Info-Mac Archive shareware submission by author David A.
      Belsley (July 1995); in-app Instructions explicitly state "This is 'shareware';
      pass it on to your friends."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat-binary Marienbad 4.2
      application (18,413 bytes, SHA-256
      8044c55ef2a8a1b2752cb9d54c2a01f4202a9b4633778579216ea31b545abf25).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4ea63983c68331de20e391398965bcdc2accb453654ae5d768fbf6004bfacd91
    size_bytes: 572
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8086
    rights_holder: David A. Belsley
    permission: >-
      Fresh Systemless capture from the freely redistributable Marienbad 4.2
      distribution.
---

**Marienbad 4.2** is a 1995 classic Macintosh Nim-like matchstick strategy game
by David A. Belsley, inspired by the matchstick game featured in *Last Year at
Marienbad*.

Take any number of consecutive matches from a single row by clicking a match and
dragging it slightly sideways in the direction of the matches you wish to
remove. The goal is to force the computer opponent to take the final match.

![Marienbad 4.2 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/4e/4ea63983c68331de20e391398965bcdc2accb453654ae5d768fbf6004bfacd91.png)
