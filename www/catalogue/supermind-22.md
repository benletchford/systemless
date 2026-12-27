---
id: supermind-22
kind: game
title: SuperMind 2.2
summary: >-
  Classic Macintosh 68K Mastermind-style color code-breaking strategy game by
  Chris Innanen, featuring configurable 2-to-10-peg patterns across eight colors,
  computer grading, and 15 guesses per round.
developer: Chris Innanen
publisher: Chris Innanen
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /super-mind-22
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 58cbe07e5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged SuperMind 2.2 BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots cleanly to the SuperMind window,
      starts a new game via SuperMind -> New Game, selects colored pegs across multiple
      columns, and submits two guesses via Make A Guess with black and white grading pegs
      across 305 frontend ticks (867 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8118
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
    type: sha256
    sha256: 798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff
    size_bytes: 400986
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/super-mind-22.hqx
    - https://github.com/benletchford/systemless/issues/8118
    - https://github.com/benletchford/systemless/issues/8653
    license: Freeware
    rights_holder: Chris Innanen
    permission: Freely redistributable freeware submitted directly to the Info-Mac Archive by
      Chris Innanen (cgi@aplcomm.jhuapl.edu).
    notes: Original BinHex-encoded self-extracting archive SuperMind2.2.sea (400,986 bytes, SHA-256
      798339ac1aa9786691af68137fcd13507abf5fe72d95c8e8d270947c6cbbd5ff) containing SuperMind v2.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: eaaa8b922fa6b2170c07d0c6e42f58c5d133abe4079947fee33bd27602369be5
    size_bytes: 1675
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8118
    rights_holder: Chris Innanen
    permission: >-
      Fresh Systemless capture from the freely redistributable SuperMind 2.2
      distribution.
- id: capture-super-mind-22
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/supermind-22/super-mind-22.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8653
    license: Freeware / Shareware (Info-Mac distribution)
    rights_holder: Chris Innanen
    permission: Captured from the unchanged super-mind-22.hqx archive running in Systemless.
---

![SuperMind 2.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/ea/eaaa8b922fa6b2170c07d0c6e42f58c5d133abe4079947fee33bd27602369be5.png)

**SuperMind 2.2** is a classic Macintosh 68K Mastermind-style code-breaking
strategy game by Chris Innanen (1994).

Deduce the computer's secret color pattern of 2 to 10 pegs chosen from 8 colors
within 15 guesses, using the black and white grading pegs returned after each
turn.
