---
id: supermind-22
kind: game
title: SuperMind v2.2
summary: >-
  Classic Macintosh 68K Mastermind-style strategy game by Chris Innanen, where
  you deduce a secret color-peg pattern in up to 15 graded guesses.
developer: Chris Innanen
publisher: InWare
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 70e7a53c9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged super-mind-22.hqx archive
      on 68K (SuperMind v2.2). Verifies startup, starting a new 5-peg game via
      the SuperMind menu, selecting color pegs, and submitting multiple graded
      guesses with black/white feedback pegs across 415 frontend ticks (982
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8478
runtime:
  executable_path: SuperMind v2.2
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/super-mind-22.hqx
    expected_sha256: 798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff
    expected_size: 400986
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/super-mind-22.hqx
    - https://github.com/benletchford/systemless/issues/8478
    license: Freeware
    rights_holder: Chris Innanen
    permission: >-
      Submitted directly by author Chris Innanen (cgi@aplcomm.jhuapl.edu) to
      the public Info-Mac archive on 9 June 1994 for free distribution.
    notes: >-
      Original BinHex self-extracting archive super-mind-22.hqx (400,986 bytes,
      SHA-256 798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff)
      containing the 68K SuperMind v2.2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/supermind-22/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8478
    license: Freeware
    rights_holder: Chris Innanen
    permission: >-
      Captured from the unchanged super-mind-22.hqx archive running in
      Systemless.
---

![SuperMind v2.2 gameplay](incoming/supermind-22/gameplay.png)

**SuperMind v2.2** is a classic Macintosh 68K Mastermind-style strategy game
created by Chris Innanen (InWare) in 1994. Deduce a secret pattern of 2 to 10
colored pegs within 15 guesses using the computer's black and white grading
feedback pegs after each turn.
