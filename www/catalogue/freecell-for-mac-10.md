---
id: freecell-for-mac-10
kind: game
title: FreeCell for Mac 1.0
summary: >-
  Classic Macintosh 68K FreeCell solitaire card game by Alberto Hung featuring
  8 tableau columns, 4 free cells, 4 home cells, and custom POV-Ray 3.0 face
  card graphics.
developer: Alberto Hung
publisher: Alberto Hung
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8a2926303
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged FreeCell for Mac 1.0
      BinHex archive (FreeCell Mac/FreeCell for Mac ) on Classic 68K at
      640x480. Boots directly to the dealt 8-column FreeCell table, moves Ace
      of Hearts, Ace of Diamonds, and Ace of Spades to the home cells, and
      moves 8 of Hearts from column 7 to the first free cell (exposing 8 of
      Clubs) across 350 frontend ticks (950 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7590
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
    expected_sha256: a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e
    expected_size: 61799
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
    - https://github.com/benletchford/systemless/issues/7590
    license: Shareware
    rights_holder: Alberto Hung
    permission: >-
      Author-submitted shareware explicitly uploaded by Alberto Hung
      (ahung@Telcel.Net.VE) to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing FreeCell for Mac 1.0
      for Classic 68K Macintosh (61,799 bytes, SHA-256
      a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/freecell-for-mac-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7590
    rights_holder: Alberto Hung
    permission: >-
      Fresh Systemless capture from the freely redistributable FreeCell for Mac
      1.0 Macintosh shareware application.
    notes: >-
      640-by-460 content-only Classic 68K gameplay capture showing an active
      FreeCell deal with three Aces moved to the home cells and 8 of Hearts
      placed in the first free cell, excluding the Classic Mac menu bar and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
- https://github.com/benletchford/systemless/issues/7590
---

Play **FreeCell for Mac 1.0** (1997), **Alberto Hung's** classic Macintosh 68K
FreeCell solitaire card game with custom POV-Ray 3.0 face card graphics. Move
all 52 cards from the eight tableau columns to the four home cells by suit from
Ace to King, using the four free cells as temporary storage.

![FreeCell for Mac 1.0 gameplay](incoming/freecell-for-mac-10/gameplay.png)

## Getting Started

- Click a source card or column, then click the destination column, free cell,
  or home cell to move cards.
- Build tableau columns in descending rank with alternating colors, and build
  home cells up by suit from Ace to King.
- Use the **Game** menu to start a new deal at any time.
