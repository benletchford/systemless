---
id: alans-solitaire-103
kind: game
title: Alan's Solitaire 1.0.3
summary: >-
  Classic PowerPC Macintosh pyramid-style solitaire card game by Alan Ewalt
  where you clear a 28-card pyramid by matching sequential ranks against the
  discard pile.
developer: Alan Ewalt
publisher: Ewalt Enterprises, Inc.
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 92891c4ea
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Alan's Solitaire 1.0.3
      BinHex archive (Alan’s Solitaire 1.0.3/Solitaire) on PowerPC. Dismisses
      the About Solitaire shareware dialog, activates the 600x400 Solitaire
      table, deals 9♦ via Hit (23 to 22 cards left in deck), and plays three
      consecutive pyramid cards (10♥, J♦, Q♥) reducing the board from 28 to 25
      cards across 386 frontend ticks (386 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8796
runtime:
  executable_path: Alan’s Solitaire 1.0.3/Solitaire
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/alans-solitaire-103.hqx
    expected_sha256: 4b170e7ad7799ce668b2758ac2a4c8ef4a8247923651a07207e8e4cd8ac59833
    expected_size: 210584
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/alans-solitaire-103.hqx
    - https://github.com/benletchford/systemless/issues/8796
    license: Shareware
    rights_holder: Alan Ewalt
    permission: >-
      Freely redistributable shareware submitted directly by author Alan Ewalt
      (aewalt@aol.com) to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing the Alan’s Solitaire 1.0.3 PowerPC
      application (210,584 bytes, SHA-256
      4b170e7ad7799ce668b2758ac2a4c8ef4a8247923651a07207e8e4cd8ac59833).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/alans-solitaire-103/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8796
    rights_holder: Alan Ewalt
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      release of Alan's Solitaire 1.0.3 classic Macintosh application.
    notes: >-
      Content-only 600x400 gameplay capture of Alan's Solitaire 1.0.3 on
      PowerPC showing the 28-card pyramid mid-game after playing three
      consecutive cards, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/alans-solitaire-103.hqx
- https://github.com/benletchford/systemless/issues/8796
---

![Alan's Solitaire 1.0.3 gameplay](incoming/alans-solitaire-103/screenshot.png)

Clear a 28-card pyramid in **Alan's Solitaire 1.0.3**, a 1998 PowerPC Macintosh
card game by **Alan Ewalt** (**Ewalt Enterprises, Inc.**).

## Getting Started

- Dismiss the **About Solitaire** dialog on startup to reveal the board and
  player statistics window, then click the **Solitaire** window to begin.
- Click uncovered pyramid cards that are one rank higher or lower than the top
  discard card to remove them, or click **Hit** to draw the next card from the
  deck.
