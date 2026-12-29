---
id: life-101
kind: game
title: Life 1.01
summary: >-
  Classic 68K Macintosh implementation of Conway's Game of Life cellular
  automaton by Daniel Selin and Johan Sörlin, featuring configurable cell
  counts, offsets, and live generation plotting.
developer: Daniel Selin and Johan Sörlin
publisher: Daniel Selin and Johan Sörlin
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: b666af0b7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged life-101.hqx archive on
      classic 68K. Launches cleanly, runs Conway's Game of Life cellular
      automaton with visible multi-generation evolution between tick 10 and
      tick 70, opens the Options menu cleanly (Check Death, System Plot, Set
      Number Of Cells, Cells Offset), and runs 94 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8925
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/life-101.hqx
    expected_sha256: 0d058b38764fc461eb4abc580df6f01d36d6782eab0aa10737d2830f5b850515
    expected_size: 50593
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/life-101.hqx
    - https://github.com/benletchford/systemless/issues/8925
    license: Freeware / E-Mailware (submitted to Info-Mac)
    rights_holder: Daniel Selin and Johan Sörlin
    permission: >-
      Submitted to the Info-Mac archive as E-Mailware ("You don't pay") for
      public distribution.
    notes: >-
      Original BinHex archive life-101.hqx (50,593 bytes, SHA-256
      0d058b38764fc461eb4abc580df6f01d36d6782eab0aa10737d2830f5b850515),
      containing the 68K Life 1.01 application ported to Symantec C by Johan
      Sörlin from Daniel Selin's Turbo Pascal source.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/life-101/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8925
    license: Freeware / E-Mailware (submitted to Info-Mac)
    rights_holder: Daniel Selin and Johan Sörlin
    permission: >-
      Captured from the unchanged life-101.hqx archive running in Systemless.
---

![Life 1.01 gameplay](incoming/life-101/screenshot.png)

**Life 1.01** is a classic 68K Macintosh implementation of Conway's Game of
Life by Daniel Selin and Johan Sörlin. Watch artificial life patterns evolve
across generations with configurable cell counts, offsets, and plotting options.
