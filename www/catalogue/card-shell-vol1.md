---
id: card-shell-vol1
kind: game
title: Card Shell Volume 1
summary: >-
  Classic 1993 Macintosh 68K solitaire card game collection by Ralph S.
  Sutherland (The Republic, The Chance, The Garden, and The Giant), featuring 256-colour
  card graphics, 40 deck designs, 60 background patterns, full undo/redo, and
  tournament save files.
developer: Ralph S. Sutherland
publisher: Info-Mac Archive
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: bcb27f18d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged card-shell-vol1-101.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Launches The Republic (default
      executable of the four-game collection), renders the 256-colour solitaire
      tableau, and flips two stock-pile cards (8 of Diamonds, then 8 of Hearts) via mouse
      clicks across 370 frontend ticks (970 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8212
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 1d28b8808d35590a9cc9edb9bee1317831d8d004fad132ba7a910c74a9d79831
    size_bytes: 364538
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/card-shell-vol1-101.hqx
    - https://github.com/benletchford/systemless/issues/8212
    license: Freeware
    rights_holder: Ralph S. Sutherland
    permission: >-
      Author-submitted freeware ("Freeware, Enjoy!") uploaded by Ralph S. Sutherland
      to the Info-Mac Archive on 25 August 1993 for public redistribution.
    notes: >-
      Original BinHex-encoded archive card-shell-vol1-101.hqx (364,538 bytes, SHA-256
      1d28b8808d35590a9cc9edb9bee1317831d8d004fad132ba7a910c74a9d79831) containing
      Card Shell Volume 1 v1.0.1 (The Republic, The Chance, The Garden, and The Giant) for
      Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: dfd63485256f18a4d287197a4964a8875ef67733af8060ccaa2f8b97bab671ca
    size_bytes: 12854
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8212
    rights_holder: Ralph S. Sutherland
    permission: >-
      Fresh Systemless capture from the freely redistributable Card Shell Volume 1
      v1.0.1 Info-Mac archive distribution.
    notes: >-
      526-by-435 content-only Classic 68K gameplay capture showing The Republic
      mid-game after flipping two cards from the stock pile.
---

**Card Shell Volume 1** (v1.0.1) is a 1993 Classic 68K Macintosh solitaire
collection written by Ralph S. Sutherland, bundling four full-colour card games
(**The Republic**, **The Chance**, **The Garden**, and **The Giant**) built on a
shared 256-colour card framework.

![Card Shell Volume 1 gameplay](https://assets.systemless.org/catalogue/media/sha256/df/dfd63485256f18a4d287197a4964a8875ef67733af8060ccaa2f8b97bab671ca.png)

Play solitaire with 40 card-back designs, 60 background patterns, full
undo/redo history, and automatic game saving.
