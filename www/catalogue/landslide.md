---
id: landslide
kind: game
title: "LandSlide"
summary: >-
  Classic Macintosh 68K Hex-style strategy board game by John O'Fallon (Maxum
  Development Corp.) played on a 16x16 hexagonal grid.
developer: John O'Fallon
publisher: Maxum Development Corp.
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: d79753c99
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged land-slide.hqx archive on
      Classic 68K at 800x600. Dismisses the shareware splash screen, places six
      alternating red and green hex tiles on the 16x16 board, updates the turn
      indicator, move counter (Moves: 6), and timer (Time: 2), and runs cleanly
      across 385 frontend ticks (985 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9125
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    expected_sha256: fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f
    expected_size: 52438
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    - https://github.com/benletchford/systemless/issues/9125
    license: Shareware ($10.00, Info-Mac)
    rights_holder: Maxum Development Corp.
    permission: >-
      Classic Macintosh shareware game by John O'Fallon / Maxum Development
      Corp. distributed via the Info-Mac Archive with intact archive
      redistribution permitted.
    notes: >-
      Original BinHex-encoded StuffIt 3.0 archive land-slide.hqx (52,438 bytes,
      SHA-256 fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f)
      containing the 68K Macintosh application LandSlide.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/landslide/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9125
    license: Shareware ($10.00, Info-Mac)
    rights_holder: Maxum Development Corp.
    permission: >-
      Captured from the unchanged land-slide.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 506x297 gameplay screenshot of LandSlide showing the 16x16
      hexagonal board mid-game after six moves.
---

**LandSlide** is a classic Macintosh 68K strategy board game by **John O'Fallon**
of **Maxum Development Corp.** (1993), distributed through the Info-Mac Archive.

Two players (human vs. human or human vs. computer) take turns placing colored
tiles on a 16x16 hexagonal grid, competing to connect opposite sides of the
board with an unbroken path of their own color.

![LandSlide gameplay](incoming/landslide/screenshot.png)
