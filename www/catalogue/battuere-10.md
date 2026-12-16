---
id: battuere-10
kind: game
title: Battuere 1.0
summary: >-
  Classic Macintosh 68K 3D raytraced strategy board game by Jamie Morgan played
  on an 8x8 granite gameboard with striped pawns, variable-ply Minimax AI, LED
  move clocks, and an overhead tactical view.
developer: Jamie Morgan
publisher: Info-Mac
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 0d8811aec
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Battuere 1.0 BinHex archive
      on Classic 68K at 800x600. Advances past the splash screen to the High Scores
      board view, selects File -> New, receives the Blue Minimax AI opening move,
      and drags two Red pawns forward on the 3D granite board with two further Blue
      AI replies, live Overhead view updates, and ticking LED Game Time clocks
      across 815 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7889
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/battuere-10.hqx
    expected_sha256: b00dc331ec17dca8c28334827abf646aca4c475e1e418096dad036a53ad8b644
    expected_size: 670579
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/battuere-10.hqx
    - https://github.com/benletchford/systemless/issues/7889
    license: Shareware
    rights_holder: Jamie Morgan
    permission: >-
      Author-submitted $15 shareware distribution uploaded to Info-Mac by Jamie
      Morgan ("From: jrmorgan@MIT.EDU (Jamie Morgan)", "Subject: Battuere 1.0").
    notes: >-
      Original BinHex-encoded archive of Battuere 1.0 (670,579 bytes, SHA-256
      b00dc331ec17dca8c28334827abf646aca4c475e1e418096dad036a53ad8b644).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/battuere-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7889
    rights_holder: Jamie Morgan
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Battuere
      1.0 shareware distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing the active 3D
      raytraced granite gameboard, Red and Blue striped pawns after opening moves
      against the Minimax AI, LED Game Time clocks, and Overhead tactical view,
      with no Classic Mac menu bar or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/battuere-10.hqx
- https://github.com/benletchford/systemless/issues/7889
---

Battuere 1.0 is a classic Macintosh strategy board game by Jamie Morgan inspired
by Martin Gardner's Mathematical Recreations column. Face a friend or a
variable-ply Minimax computer opponent across a raytraced 3D granite 8x8 board
with animated pawns, LED move timers, and a miniature overhead view.
