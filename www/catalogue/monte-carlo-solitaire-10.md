---
id: monte-carlo-solitaire-10
kind: game
title: Monte Carlo Solitaire 1.0
summary: >-
  Classic Macintosh 68K 5x5 grid solitaire card game by Mike and Shari Houser
  (InterStellar Software) where players remove adjacent matching pairs and
  consolidate remaining cards to clear the deck in the fewest deals.
developer: Mike and Shari Houser
publisher: InterStellar Software
year: 1995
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
    systemless_version: df903aeec
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Monte Carlo Solitaire 1.0
      BinHex archive on Classic 68K at 800x600. Launches cleanly into the 420x397
      5x5 solitaire board (Score: 52, Consolidations: 0, 27 cards in deck), removes
      four adjacent matching pairs (8S+8C, 9S+9C, 4S+4C, QH+QC) to drop Score to 44
      and enable Consolidate, then consolidates to shift remaining cards, deal 8 new
      cards (27 to 19), and increment Consolidations to 1 across 417 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7870
runtime:
  screen_size:
  - 800
  - 600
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
    - https://github.com/benletchford/systemless/issues/7870
    license: Shareware
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Author-submitted shareware uploaded directly to Info-Mac by Mike and Shari
      Houser (InterStellar Software, 2 Jan 1995) with explicit permission to share:
      "Monte Carlo Solitaire 1.0 is shareware. The license is $5. We hope you enjoy
      the game and show it to all of your friends."
    notes: >-
      Original BinHex-encoded StuffIt archive of Monte Carlo Solitaire 1.0 by
      Mike and Shari Houser / InterStellar Software (56,289 bytes, SHA-256
      154b062d69b84f7b0770d8fb82e2614cc712859e9470ff79fda77612bc9e2e8a).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/monte-carlo-solitaire-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7870
    rights_holder: Mike and Shari Houser (InterStellar Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Monte Carlo
      Solitaire 1.0 distribution.
    notes: >-
      420-by-397 content-only Classic 68K gameplay capture showing an active 5x5
      Monte Carlo Solitaire board after removing four pairs and consolidating
      (Score: 44, Consolidations: 1, 19 cards remaining in deck), with no Classic
      Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/monte-carlo-10.hqx
- https://github.com/benletchford/systemless/issues/7870
---

Monte Carlo Solitaire 1.0 is a classic Macintosh 68K solitaire card game by Mike
and Shari Houser of InterStellar Software. Twenty-five cards are dealt in a 5x5
grid; click adjacent matching pairs (horizontally, vertically, or diagonally) to
remove them, then press **Consolidate** to shift remaining cards and deal from the
deck until all cards are cleared.

![Monte Carlo Solitaire 1.0 gameplay](incoming/monte-carlo-solitaire-10/gameplay.png)
