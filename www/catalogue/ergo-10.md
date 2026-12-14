---
id: ergo-10
kind: game
title: Ergo 1.0
summary: >-
  Classic Macintosh 68K abstract tile-flipping strategy puzzle game by Michael
  Love. Click tiles on a 4x4, 6x6, or 8x8 grid to flip them and their linked
  neighbors until the entire board matches a single color.
developer: Michael Love
publisher: Info-Mac
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 6424e6cf2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Ergo 1.0 BinHex archive
      (ergo-10.hqx) on Classic 68K (Ergo ƒ/Ergo). Dismisses the unregistered shareware notice,
      opens File -> New Game, starts a 4x4 2-color board with animated tile reveal
      (Score 1000, Bonus 500, Skips 0), and clicks the top-left active tile to flip it and
      its adjacent neighbors across 394 frontend ticks (962 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7613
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
    sha256: c91646c4f73fe43878ac16bb257bc3683d2093607f0cb9eb0ca2fc77660e4c91
    size_bytes: 621605
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/ergo-10.hqx
    - https://github.com/benletchford/systemless/issues/7613
    license: Shareware
    rights_holder: Michael Love
    permission: >-
      Classic Macintosh shareware submitted by Michael Love to the Info-Mac archive
      (/info-mac/game/brd/ergo-10.hqx, June 1997) for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Ergo 1.0 for Classic 68K
      Macintosh (621,605 bytes, SHA-256
      c91646c4f73fe43878ac16bb257bc3683d2093607f0cb9eb0ca2fc77660e4c91).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9de1b474b6c9518201f28c10aadaaf653838ef215efe330846ddcc5b7f109f32
    size_bytes: 12049
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7613
    rights_holder: Michael Love
    permission: >-
      Fresh Systemless capture from the freely redistributable Ergo 1.0 Macintosh
      shareware distribution.
    notes: >-
      512-by-384 content-only Classic 68K gameplay capture showing Ergo 1.0 mid-game
      on a 4x4 2-color board during a tile-flip move (Score 1000, Bonus 500, Skips 0),
      excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/ergo-10.hqx
- https://github.com/benletchford/systemless/issues/7613
---

![Ergo 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/9d/9de1b474b6c9518201f28c10aadaaf653838ef215efe330846ddcc5b7f109f32.png)

Play **Ergo 1.0** (1997) by Michael Love, a classic Macintosh 68K abstract
tile-flipping strategy game. Start a 4×4, 6×6, or 8×8 board and click tiles to
change their color along with their linked neighbors until every active tile on
the grid matches.

## Getting Started

- Dismiss the opening shareware notice by clicking **OK**.
- Choose **File → New Game** to select your grid size, number of colors, and
  change complexity, then click **Start Game**.
- Click any colored tile to flip it and its linked neighbors, aiming to unify
  the board while preserving your bonus score.
