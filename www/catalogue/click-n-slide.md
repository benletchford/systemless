---
id: click-n-slide
kind: game
title: Click 'N Slide 1.1
summary: >-
  Classic PowerPC Macintosh sliding picture puzzle game by NetCent
  Communications (NCBuy Development) featuring multiple photographs and four
  grid sizes from 3x3 to 6x6.
developer: NetCent Communications
publisher: NCBuy Entertainment Network
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 2ff7244a8
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged click-n-slide.hqx archive
      on PowerPC at 800x600. Boots past the NCBuy Entertainment Network intro
      into the 3x3 Snow Leopard sliding puzzle, slides two consecutive tiles
      into the empty slot (incrementing moves from 0 to 2), switches preview
      pictures with NEXT, and selects the 4x4 grid size across 1,040 frontend
      ticks (1,040 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8365
runtime:
  executable_path: clicknslide
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: ab99fc352b1ed8c91236433642da1796e6d2d809fc402726629ae04c26a6018c
    size_bytes: 697178
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/click-n-slide.hqx
    - https://github.com/benletchford/systemless/issues/8365
    license: Freeware
    rights_holder: NetCent Communications
    permission: "Author-submitted classic Macintosh freeware distributed via the Info-Mac Archive by Keith McLeod (NCBuy Development). Submission header explicitly grants: \"May be distributed freely, online or via CD-ROM providing that the software is not altered.\""
    notes: >-
      Original BinHex-encoded archive click-n-slide.hqx (697,178 bytes, SHA-256
      ab99fc352b1ed8c91236433642da1796e6d2d809fc402726629ae04c26a6018c)
      containing the PowerPC executable clicknslide.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ba6fc4e3edc492edc4811435b79a1d41c461a9ab747c6167ba666d68ab89b1d9
    size_bytes: 179396
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8365
    license: Freeware
    rights_holder: NetCent Communications
    permission: >-
      Fresh Systemless capture from the freely redistributable Click 'N Slide
      1.1 Info-Mac freeware distribution.
    notes: >-
      PowerPC 550x400 content-only gameplay capture of Click 'N Slide 1.1 on the
      3x3 Snow Leopard puzzle after two consecutive tile slides.
---

![Click 'N Slide 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/ba/ba6fc4e3edc492edc4811435b79a1d41c461a9ab747c6167ba666d68ab89b1d9.png)

**Click 'N Slide 1.1** is a classic PowerPC Macintosh sliding picture puzzle
game by **NetCent Communications** (**NCBuy Entertainment Network**).

Click any tile adjacent to the empty space to slide it into place and
reassemble the jumbled photograph. Choose from multiple pictures using
**PREV** and **NEXT**, pick a **3x3**, **4x4**, **5x5**, or **6x6** grid
size, and click **PLAY** to start a new board.
