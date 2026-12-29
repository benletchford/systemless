---
id: landslide
kind: game
title: LandSlide
summary: >-
  Classic 1993 68K Macintosh color strategy board game by John O'Fallon and Maxum
  Development Corp., played on a 16x16 hexagonal grid where two players race to
  connect opposite sides of the board.
developer: John O'Fallon / Maxum Development Corp.
publisher: Maxum Development Corp.
year: 1993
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
    systemless_version: 2050f6211
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged LandSlide BinHex archive on 68K
      (--prefer-classic-68k). Boots to the shareware splash screen, dismisses on click
      to the 16x16 color hex board, and executes three alternating player moves (red,
      green, red) with accurate hex placement, move count, timer, and turn transitions
      across 534 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8076
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f
    size_bytes: 52438
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    - https://github.com/benletchford/systemless/issues/8076
    license: Shareware
    rights_holder: Maxum Development Corp.
    permission: >-
      Publicly distributed shareware ($10 registration) submitted to the Info-Mac
      Archive (21 Feb 1994) for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt 3.0 archive containing the 68K LandSlide
      application (52,438 bytes, SHA-256
      fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 11acefe243a5ddedcf75ec518afb2196bf4cebbfa0a288b7cb0efa095eda1e03
    size_bytes: 3892
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8076
    rights_holder: Maxum Development Corp.
    permission: >-
      Fresh Systemless capture from the freely redistributable LandSlide shareware
      distribution.
---

**LandSlide** is a 1993 68K Macintosh strategy board game by John O'Fallon and
Maxum Development Corp. Two players — human vs. human or human vs. computer —
take turns placing red and green hexagonal tiles on a 16x16 grid to build an
unbroken chain connecting their opposite sides of the board.

![LandSlide gameplay](https://assets.systemless.org/catalogue/media/sha256/11/11acefe243a5ddedcf75ec518afb2196bf4cebbfa0a288b7cb0efa095eda1e03.png)

Click the splash screen to begin, then click any empty hex to claim it. Use the
**Options** and **Opponent** menus to configure game settings and computer
opponents.
