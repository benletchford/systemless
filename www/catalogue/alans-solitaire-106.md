---
id: alans-solitaire-106
kind: game
title: Alan's Solitaire 1.0.6
summary: >-
  Classic Macintosh PowerPC pyramid-style sequential solitaire card game by Alan
  Ewalt where players clear a 28-card pyramid by matching cards one rank higher or
  lower than the waste pile.
developer: Alan Ewalt
publisher: Alan Ewalt
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 15e9cdada
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Alan's Solitaire 1.0.6 BinHex
      archive (Alan's Solitaire 1.0.6/Alan's Solitaire) on PowerPC at 800x600. Dismisses
      the About Alan's Solitaire dialog, clicks Hit to draw a card from the deck (23
      to 22), and plays a three-card ascending run from the pyramid (10 of Hearts, Jack
      of Hearts, Queen of Hearts; board 28 to 25) across 285 frontend ticks (285 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7586
runtime:
  executable_path: Alan's Solitaire 1.0.6/Alan's Solitaire
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 513c74f0928c2c91a7117ee0607333353ee8bf08a9033f03e10e2d94599863d1
    size_bytes: 212846
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/alans-solitaire-106.hqx
    - https://github.com/benletchford/systemless/issues/7586
    license: Shareware
    rights_holder: Alan Ewalt
    permission: >-
      Author-submitted shareware explicitly uploaded by Alan Ewalt (ewalt@apple.com)
      to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Alan's Solitaire 1.0.6 for
      PowerPC (212,846 bytes, SHA-256
      513c74f0928c2c91a7117ee0607333353ee8bf08a9033f03e10e2d94599863d1).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b508f0aa4d1cdd8df59abe29f83d05372a4371e6d0c2544e8b895f31b0a5a4e6
    size_bytes: 33795
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7586
    rights_holder: Alan Ewalt
    permission: >-
      Fresh Systemless capture from the freely redistributable Alan's Solitaire 1.0.6
      Macintosh shareware application.
    notes: >-
      600-by-400 content-only PowerPC gameplay capture showing an active pyramid
      solitaire hand in progress after playing a 10-J-Q run (25 cards on board, 22 in
      deck), excluding the Classic Mac menu bar, window border, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/alans-solitaire-106.hqx
- https://github.com/benletchford/systemless/issues/7586
---

Play **Alan's Solitaire 1.0.6** (2000), **Alan Ewalt's** crisp classic Macintosh
PowerPC solitaire card game. Clear all 28 cards from the seven-row pyramid by
clicking exposed cards that are one rank higher or lower than the current waste
card, drawing from the stock pile whenever you need a fresh run.

![Alan's Solitaire 1.0.6 gameplay](https://assets.systemless.org/catalogue/media/sha256/b5/b508f0aa4d1cdd8df59abe29f83d05372a4371e6d0c2544e8b895f31b0a5a4e6.png)

## Getting Started

- Click the **About Alan's Solitaire** dialog on startup to reveal the dealt
  pyramid.
- Click any uncovered pyramid card that is one rank above or below the face-up
  card in the top-right waste pile to move it onto the pile.
- Click **Hit** (or press **Return**) to draw the next card from the deck, or
  **Deal** to start a new game.
