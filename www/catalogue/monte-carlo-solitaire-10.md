---
id: monte-carlo-solitaire-10
kind: game
title: "Monte Carlo Solitaire 1.0"
summary: >-
  Classic Macintosh 68K 5x5 grid solitaire card game by Mike and Shari Houser
  (InterStellar Software) where you remove adjacent matching pairs and
  consolidate the deck.
developer: Mike and Shari Houser
publisher: InterStellar Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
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
    systemless_version: 6e9579881
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged monte-carlo-10.hqx
      archive on Classic 68K at 800x600. Deals the 5x5 card grid (Score: 52,
      27 cards in deck), removes four adjacent matching pairs (Score: 52 -> 44),
      enables and executes Consolidate (Consolidations: 0 -> 1, deck: 27 -> 19),
      and runs cleanly across 264 frontend ticks (860 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9129
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/monte-carlo-10.hqx
    expected_sha256: 154b062d69b84f7b0770d8fb82e2614cc712859e9470ff79fda77612bc9e2e8a
    expected_size: 56289
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/monte-carlo-10.hqx
    - https://github.com/benletchford/systemless/issues/9129
    license: Shareware (Info-Mac)
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Author-submitted classic Macintosh shareware
      (From: houser@cyberspace.com, Mike Houser) distributed via the Info-Mac
      Archive with intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive monte-carlo-10.hqx (56,289 bytes,
      SHA-256 154b062d69b84f7b0770d8fb82e2614cc712859e9470ff79fda77612bc9e2e8a)
      containing the 68K Macintosh application Monte Carlo Solitaire 1.0 and
      documentation.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/monte-carlo-solitaire-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9129
    license: Shareware (Info-Mac)
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Captured from the unchanged monte-carlo-10.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 420x397 gameplay screenshot of Monte Carlo Solitaire 1.0
      showing the 5x5 card grid, deck counter, Score, and Consolidations after
      removing four matching pairs and consolidating.
---

**Monte Carlo Solitaire 1.0** is a classic Macintosh 68K solitaire card game by
**Mike and Shari Houser** (**InterStellar Software**), submitted to the Info-Mac
Archive in 1995.

Twenty-five cards are dealt into a 5x5 grid. Click any two horizontally,
vertically, or diagonally adjacent cards of the same rank to remove them, then
click **Consolidate** to shift remaining cards together and deal replacements
from the deck.

![Monte Carlo Solitaire 1.0 gameplay](incoming/monte-carlo-solitaire-10/screenshot.png)
