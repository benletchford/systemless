---
id: landslide
kind: game
title: LandSlide
summary: >-
  1993 classic Macintosh hexagonal strategy board game by John O'Fallon (Maxum
  Development Corp.) where two players or a computer opponent race to connect
  opposite sides of a 16x16 hex grid.
developer: John O'Fallon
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
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 13e77d371
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged land-slide.hqx archive on
      Classic 68K. Boots cleanly to the LandSlide shareware splash screen,
      dismisses on click to the 16x16 hexagonal board, and accepts alternating
      Player One (red) and Player Two (green) hex placements across 6 moves
      (492 frontend ticks, zero budget-exhausted frames).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8874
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
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/land-slide.hqx
    - https://github.com/benletchford/systemless/issues/8874
    license: Shareware (Info-Mac archive)
    rights_holder: Maxum Development Corp.
    permission: >-
      Distributed as $10 shareware by John O'Fallon / Maxum Development Corp.
      via the Info-Mac archive (October 1993 Home & School Mac Collection).
    notes: >-
      Original BinHex archive land-slide.hqx (52,438 bytes, SHA-256
      fda801739a67befb8dd6e65aabaf85560b058ed6b066d08cb3264e8bb583ad6f),
      containing the Classic 68K LandSlide application.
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
    - https://github.com/benletchford/systemless/issues/8874
    license: Shareware (Info-Mac archive)
    rights_holder: Maxum Development Corp.
    permission: >-
      Captured from the unchanged land-slide.hqx archive running in Systemless.
---

![LandSlide gameplay](incoming/landslide/screenshot.png)

**LandSlide** is a 1993 classic Macintosh hexagonal strategy board game by John
O'Fallon (Maxum Development Corp.). Two players—human vs. human or human vs.
computer—take turns placing colored hex pieces on a 16x16 board, racing to
connect opposite borders of their own color.
