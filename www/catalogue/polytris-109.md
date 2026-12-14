---
id: polytris-109
kind: game
title: Polytris 1.09
summary: >-
  Classic Macintosh 256-color falling-polyomino puzzle game by S. T. Han
  featuring 29 kinds of 1-to-5-square blocks, bombs, weights, and water balloons.
developer: S. T. Han
publisher: S. T. Han
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 5d1b1be2b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Polytris 1.09 BinHex archive
      (polytris-109.hqx) on Classic 68K. Boots cleanly to the Polytris title overlay,
      clicks OK to reach the ready board, opens Polytris -> New Game to spawn and drop
      falling polyomino blocks with two upcoming-piece previews and score display, and
      runs 396 frontend ticks (958 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7669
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
    sha256: e80339bb257c982194ff1f6be6ef47acf40546708768fe5dc6c1f6cbc36930ed
    size_bytes: 314352
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/polytris-109.hqx
    - https://github.com/benletchford/systemless/issues/7669
    license: Shareware
    rights_holder: S. T. Han
    permission: >-
      Shareware release submitted directly by the author (STH@ecl.psu.edu /
      STH@kagi.com) to the public Info-Mac archive (/info-mac/game/arc/polytris-109.hqx) for
      public distribution.
    notes: >-
      Original BinHex-encoded archive containing Polytris 1.09 (314,352 bytes,
      SHA-256 e80339bb257c982194ff1f6be6ef47acf40546708768fe5dc6c1f6cbc36930ed).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d4c1d4aae67724825a4a52b2eaf1084713170c6d94749ce3a81b1a7f1a315763
    size_bytes: 15239
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7669
    rights_holder: S. T. Han
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Polytris
      1.09 Macintosh distribution.
    notes: >-
      512-by-322 content-only Classic 68K gameplay capture showing Polytris 1.09
      during active play with a falling polyomino block, two next-piece preview boxes,
      score counter, and 256-color spiral backdrop, excluding the Classic Mac menu bar,
      window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/polytris-109.hqx
- https://github.com/benletchford/systemless/issues/7669
---

![Polytris 1.09 gameplay](https://assets.systemless.org/catalogue/media/sha256/d4/d4c1d4aae67724825a4a52b2eaf1084713170c6d94749ce3a81b1a7f1a315763.png)

Polytris 1.09 is a classic Macintosh 256-color falling-block puzzle game by S. T.
Han. Clear rows without holes using 29 kinds of 1-to-5-square polyominoes along
with special bombs, weights, and water balloons.
