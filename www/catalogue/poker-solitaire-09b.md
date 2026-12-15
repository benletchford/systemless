---
id: poker-solitaire-09b
kind: game
title: Poker Solitaire 0.9B
summary: >-
  Classic Macintosh 68K 5x5 grid poker solitaire card game by Michael Wolf
  (DimensionF Software) where players drag and swap cards on a 25-card table to form
  high-scoring poker hands across rows and columns.
developer: Michael Wolf
publisher: DimensionF Software
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 80efbdd0f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Poker Solitaire 0.9B BinHex
      archive on Classic 68K at 800x600. Launches cleanly into the DimensionF Software
      welcome dialog; clicking Ok dismisses it, File -> New... deals the 5x5 card table,
      and dragging 6D onto 6C swaps the two cards cleanly across 190 frontend ticks with
      zero budget-exhausted frames. Apple -> Help also opens the styled multi-topic
      Help window cleanly.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7876
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: b40c2f57e70a5eac19355d9bb56a571771faa153f605d5086645ab83711ae85e
    size_bytes: 81170
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/poker-solitaire.hqx
    - https://github.com/benletchford/systemless/issues/7876
    license: Shareware
    rights_holder: Michael Wolf (DimensionF Software)
    permission: "Author-submitted shareware uploaded directly to Info-Mac by Michael Wolf (DimensionF Software, 9 Feb 1993, \"Subject: Poker Solitaire v0.9B Submission\"); in-app Help states \"Poker Solitaire is shareware. To register, send US$5 shareware fee to: DimensionF\"."
    notes: >-
      Original BinHex-encoded Compact Pro archive of Poker Solitaire v0.9B by Michael
      Wolf / DimensionF Software (81,170 bytes, SHA-256
      b40c2f57e70a5eac19355d9bb56a571771faa153f605d5086645ab83711ae85e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 17c8beaa6e91306c019d874ea976c488b56647c0000f0be593a9d7aee6c45295
    size_bytes: 3789
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7876
    rights_holder: Michael Wolf (DimensionF Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Poker
      Solitaire 0.9B distribution.
    notes: >-
      248-by-296 content-only Classic 68K gameplay capture showing an active 5x5
      Poker Solitaire card table after dragging 6D onto 6C to swap them, with no Classic
      Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/poker-solitaire.hqx
- https://github.com/benletchford/systemless/issues/7876
---

Poker Solitaire 0.9B is a classic Macintosh 68K solitaire card game by Michael
Wolf of DimensionF Software. Twenty-five cards are dealt onto a 5x5 grid; drag
and swap cards to build the strongest poker hands across rows and columns.

![Poker Solitaire 0.9B gameplay](https://assets.systemless.org/catalogue/media/sha256/17/17c8beaa6e91306c019d874ea976c488b56647c0000f0be593a9d7aee6c45295.png)
