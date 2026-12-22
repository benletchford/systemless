---
id: romi
kind: game
title: Romi 1.7.1
summary: >-
  Classic 68K Macintosh Rummy tile game by Gérard Brochu where you form sets
  and runs against the computer across three difficulty levels.
developer: Gérard Brochu
publisher: Gérard Brochu
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: e7a7a25cd
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Romi 1.7.1 BinHex archive
      (romi-1.7.1/romi) on 68K. Dismisses the shareware notice, starts a new
      game, deals 14 tiles onto the wooden rack, accepts drag-and-drop melding
      of a valid opening set (13♣, 13♦, 13♥) onto the board grid with opening
      confirmation, and accepts drawing a tile and handing off to the computer
      opponent across 355 frontend ticks (955 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8763
runtime:
  executable_path: romi-1.7.1/romi
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/romi-171.hqx
    expected_sha256: 7ddb16fbbfba663170ac6f8f6302bfe3862e9bce0e7b3ce11aac0d833e08680a
    expected_size: 274119
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/romi-171.hqx
    - https://github.com/benletchford/systemless/issues/8763
    license: Shareware
    rights_holder: Gérard Brochu
    permission: >-
      Freely redistributable classic Macintosh shareware game by Gérard Brochu,
      author-submitted to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing romi-1.7.1/romi (274,119 bytes,
      SHA-256
      7ddb16fbbfba663170ac6f8f6302bfe3862e9bce0e7b3ce11aac0d833e08680a).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/romi/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8763
    rights_holder: Gérard Brochu
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Romi
      1.7.1 classic Macintosh application.
    notes: >-
      Content-only 610x407 gameplay capture of Romi 1.7.1 on 68K showing an
      accepted opening meld (13♣, 13♦, 13♥) on the board grid, remaining hand
      tiles on the wooden rack, and the turn timer, with no Classic Mac menu bar
      or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/romi-171.hqx
- https://github.com/benletchford/systemless/issues/8763
---

![Romi 1.7.1 gameplay](incoming/romi/screenshot.png)

Play classic tile-based Rummy in **Romi 1.7.1**, a 1999 68K Macintosh game by
**Gérard Brochu**. Arrange numbered, suited tiles into valid sets and runs on
the shared board and race to empty your wooden rack against the computer at
three difficulty levels.

## Getting Started

- Click **OK** to dismiss the shareware notice, then click anywhere inside the
  **Romi** window to deal your starting hand of 14 tiles.
- Drag tiles from your wooden rack onto the grid to form an opening meld of at
  least 30 points (sets of three or four matching numbers in different suits, or
  runs of three or more consecutive numbers in the same suit).
- Click the hand-and-cards icon on the right to draw a tile and end your turn
  when you cannot or choose not to play.
