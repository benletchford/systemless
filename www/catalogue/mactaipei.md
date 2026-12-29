---
id: mactaipei
kind: game
title: MacTaipei 1.0.0
summary: >-
  Classic 1998 Macintosh Color QuickDraw Mahjong solitaire tile-matching game
  with a 144-tile stacked layout, live elapsed timer, and high-score tracking.
developer: fb@knoware.nl
publisher: fb@knoware.nl
year: 1998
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
    systemless_version: cae85ea91
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mactaipei.hqx archive on
      classic 68K (--prefer-classic-68k). Boots directly into the 144-tile Mahjong solitaire
      board, selects the center-top 8-Characters tile (highlighting it and displaying
      "Select another Tile"), and matches it with the free top-right 8-Characters tile,
      removing both tiles, revealing the tiles underneath, decrementing the counter
      from 144 to 142 tiles left, and advancing the timer from 1 to 2 seconds across 208
      frontend ticks (808 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8159
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: ab81a87ace092473da2d3aa83dc690d8ef1f61d59e5792b292cc18c6ad568e93
    size_bytes: 187706
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mactaipei.hqx
    - https://github.com/benletchford/systemless/issues/8159
    license: Freeware
    rights_holder: fb@knoware.nl
    permission: "Unchanged original Macintosh BinHex archive of MacTaipei 1.0.0 submitted directly by its author (fb@knoware.nl) to the Info-Mac Archive with explicit permission: \"Please include MacTaipei in the Info-Mac archives on the internet and any CD-Rom.\""
    notes: >-
      Original BinHex-encoded StuffIt archive mactaipei.hqx (187,706 bytes, SHA-256
      ab81a87ace092473da2d3aa83dc690d8ef1f61d59e5792b292cc18c6ad568e93) containing
      MacTaipei 1.0.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ea966b315179be542655b8d0f2c943da00787ca0521a4b8144567bd49978212d
    size_bytes: 26683
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8159
    rights_holder: fb@knoware.nl
    permission: >-
      Fresh Systemless capture from the freely redistributable MacTaipei 1.0.0
      Info-Mac distribution.
    notes: >-
      460-by-330 content-only Classic 68K gameplay capture showing the MacTaipei
      board after matching and removing the first pair of 8-Characters tiles (142 tiles
      left, 2 seconds played), excluding the Classic Mac menu bar and window title bar.
---

![MacTaipei 1.0.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/ea/ea966b315179be542655b8d0f2c943da00787ca0521a4b8144567bd49978212d.png)

**MacTaipei 1.0.0** is a 1998 Classic Macintosh Color QuickDraw implementation
of Mahjong solitaire (also known as Taipei or Shanghai).

Clear the stacked 144-tile layout by selecting matching pairs of free tiles
while racing against the built-in elapsed timer and best-time tracker.
