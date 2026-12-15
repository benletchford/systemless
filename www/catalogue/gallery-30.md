---
id: gallery-30
kind: game
title: Gallery 3.0
summary: >-
  Classic Macintosh 68K solitaire card game by Adrian Herzog featuring optional
  Computer Aided Playing (CAP) move markers, automatic obvious moves, and
  statistical score comparisons against a non-strategy baseline.
developer: Adrian Herzog
publisher: Adrian Herzog
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 13c314260
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Gallery 3.0 BinHex archive
      (gallery-30.cpt/Gallery 3.0) on Classic 68K at 800x600. Boots cleanly into the dealt
      solitaire board (27/95), moves CAP-marked playable cards into foundation slots
      (26/94), and deals a new row of eight cards from the stock pile (33/93) across 275
      frontend ticks (875 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7760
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
    sha256: b91ccd86c1fde81bda406f0e43e76a2134122628b9e7c5375219c9d257fb3dcf
    size_bytes: 110606
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/gallery-30.hqx
    - https://github.com/benletchford/systemless/issues/7760
    license: Freeware
    rights_holder: Adrian Herzog
    permission: >-
      Author-submitted Info-Mac freeware distribution by Adrian Herzog
      (herzog@gis.geogr.unizh.ch), published directly to the public Info-Mac archive on 8 April 1993
      with the notice "Gallery is free (but my children like postcards). Enjoy!".
    notes: >-
      Original BinHex-encoded Compact Pro archive containing the Classic 68K Gallery
      3.0 application (110,606 bytes, SHA-256
      b91ccd86c1fde81bda406f0e43e76a2134122628b9e7c5375219c9d257fb3dcf).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: cc14e24098bf00d4bf36285eca6e34c2e18140c2a570527fa4b9e1ae811794b5
    size_bytes: 4954
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7760
    rights_holder: Adrian Herzog
    permission: >-
      Fresh Systemless capture from the freely redistributable Gallery 3.0 Macintosh
      freeware distribution.
    notes: >-
      426-by-296 content-only Classic 68K gameplay capture showing an in-progress
      solitaire deal (33/93) with CAP movable-card markers, foundation piles, and sidebar
      statistics, excluding the Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/gallery-30.hqx
- https://github.com/benletchford/systemless/issues/7760
---

![Gallery 3.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/cc/cc14e24098bf00d4bf36285eca6e34c2e18140c2a570527fa4b9e1ae811794b5.png)

Gallery 3.0 is a Classic Macintosh 68K solitaire card game by Adrian Herzog.
Build foundation sequences while comparing your results against a random-move
baseline, track long-term statistics, and optionally enable Computer Aided
Playing (CAP) to highlight movable cards or automate obvious moves.
