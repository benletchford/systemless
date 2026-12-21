---
id: monte-carlo-solitaire
kind: game
title: Monte Carlo Solitaire 1.0
summary: >-
  Classic Macintosh 5x5 grid solitaire card game by Mike and Shari Houser
  (InterStellar Software) where you remove adjacent matching pairs and
  consolidate the deck to clear the board in as few deals as possible.
developer: Mike and Shari Houser (InterStellar Software)
publisher: Info-Mac Archive
year: 1995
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
    systemless_version: 8a13ba749
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged monte-carlo-10.hqx archive
      on Classic 68K. Verifies clean startup into the 5x5 card grid (Score 52,
      Consolidations 0, 27 cards in deck) and removing three adjacent matching
      pairs (8S+8C, 9S+9C, QH+QC), clearing six cards from the board and
      updating Score to 46 across 275 frontend ticks (875 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8670
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/monte-carlo-10.hqx
    expected_sha256: 154b062d69b84f7b0770d8fb82e2614cc712859e9470ff79fda77612bc9e2e8a
    expected_size: 56289
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/monte-carlo-10.hqx
    - https://github.com/benletchford/systemless/issues/8670
    license: Shareware (Info-Mac distribution)
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Submitted by the authors (Mike and Shari Houser, InterStellar Software)
      for public shareware distribution via the Info-Mac Archive
      (game/crd/monte-carlo-10.hqx, 1995).
    notes: >-
      Original BinHex archive monte-carlo-10.hqx (56,289 bytes, SHA-256
      154b062d69b84f7b0770d8fb82e2614cc712859e9470ff79fda77612bc9e2e8a)
      containing the Monte Carlo Solitaire 1.0 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/monte-carlo-solitaire/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8670
    license: Shareware (Info-Mac distribution)
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Captured from the unchanged monte-carlo-10.hqx archive running in
      Systemless.
---

![Monte Carlo Solitaire 1.0 gameplay](incoming/monte-carlo-solitaire/gameplay.png)

**Monte Carlo Solitaire 1.0** is a classic Macintosh card game by Mike and Shari
Houser of InterStellar Software (1995). Twenty-five cards are dealt into a 5x5
grid; click adjacent matching pairs (horizontally, vertically, or diagonally) to
remove them, then consolidate the remaining cards and deal from the stock to
clear the board in as few deals as possible.
