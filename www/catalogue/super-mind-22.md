---
id: super-mind-22
kind: game
title: SuperMind 2.2
summary: >-
  Classic Macintosh Mastermind-style code-breaking strategy game by Chris
  Innanen in which you deduce a hidden sequence of colored pegs in up to 15
  guesses using black and white grading pegs.
developer: Chris Innanen
publisher: Info-Mac Archive
year: 1994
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
    systemless_version: 354505891
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged super-mind-22.hqx archive
      on Classic 68K. Verifies clean startup into the SuperMind board window,
      starting a new game via SuperMind -> New Game, selecting colored pegs in
      the picker grid, and submitting two guesses with "Make A Guess" to record
      graded black/white feedback pegs across 436 frontend ticks (998 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8653
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/super-mind-22.hqx
    expected_sha256: 798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff
    expected_size: 400986
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/super-mind-22.hqx
    - https://github.com/benletchford/systemless/issues/8653
    license: Freeware / Shareware (Info-Mac distribution)
    rights_holder: Chris Innanen
    permission: >-
      Submitted directly by the author (Chris Innanen) for public distribution
      via the Info-Mac Archive (game/brd/super-mind-22.hqx, June 1994).
    notes: >-
      Original BinHex archive super-mind-22.hqx (400,986 bytes, SHA-256
      798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff)
      containing SuperMind2.2.sea and the Classic 68K SuperMind v2.2
      application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/super-mind-22/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8653
    license: Freeware / Shareware (Info-Mac distribution)
    rights_holder: Chris Innanen
    permission: >-
      Captured from the unchanged super-mind-22.hqx archive running in
      Systemless.
---

![SuperMind 2.2 gameplay](incoming/super-mind-22/gameplay.png)

**SuperMind 2.2** is a classic Macintosh code-breaking strategy game by Chris
Innanen inspired by Mastermind. Choose a pattern of colored pegs from the
color picker and submit guesses to deduce the computer's hidden sequence within
15 turns using black and white grading pegs.
