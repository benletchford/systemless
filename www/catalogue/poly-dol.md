---
id: poly-dol
kind: game
title: Poly-Dol 1.09
summary: >-
  Classic Macintosh tile-shifting puzzle game by S. T. Han featuring 30 built-in
  square and hexagonal boards where you slide rows and columns of coloured discs
  to match a target pattern.
developer: S. T. Han
publisher: Info-Mac Archive
year: 1997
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
    systemless_version: 079166dc8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged poly-dol-109.hqx archive
      on Classic 68K. Verifies clean startup into the 30-board selector dialog,
      launching the first 6x6 puzzle board, and executing three row/column shift
      moves that update the grid, increment Move to 3, update Correct to 10 / 36,
      and advance Time to 00 : 02 across 206 frontend ticks (806 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8668
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-dol-109.hqx
    expected_sha256: 8cedfc25dd38544d1a30e902a57312319af73e3fc3da941a04e49fec8d97fe7a
    expected_size: 270587
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-dol-109.hqx
    - https://github.com/benletchford/systemless/issues/8668
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Submitted by the author (S. T. Han) for public shareware distribution via
      the Info-Mac Archive (game/brd/poly-dol-109.hqx, 1997).
    notes: >-
      Original BinHex archive poly-dol-109.hqx (270,587 bytes, SHA-256
      8cedfc25dd38544d1a30e902a57312319af73e3fc3da941a04e49fec8d97fe7a)
      containing the Poly-Dol 1.09 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poly-dol/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8668
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Captured from the unchanged poly-dol-109.hqx archive running in
      Systemless.
---

![Poly-Dol 1.09 gameplay](incoming/poly-dol/gameplay.png)

**Poly-Dol 1.09** is a classic Macintosh tile-shifting puzzle game by S. T. Han
(1997). Choose from 30 built-in square and hexagonal boards, then click the row
and column shift arrows to slide coloured discs until the board matches the
target configuration shown in the preview pane.
