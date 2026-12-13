---
id: critical-mass
kind: game
title: Critical Mass
summary: >-
  Classic Macintosh 68K freeware chain-reaction strategy game by Steve Budrys
  (Blind Squirrel Software) where players take turns placing bombs on a 6x5 grid
  until overloaded squares explode and capture adjacent territory.
developer: Steve Budrys
publisher: Blind Squirrel Software
year: 1992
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
    systemless_version: 7bdb71382
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Critical Mass BinHex
      archive (Critical Mass ƒ/Critical Mass) on classic 68K at 800x600. Places
      black bombs in the top-left corner to trigger a critical-mass explosion
      into adjacent squares (0,1) and (1,0) and receives white-bomb AI
      counter-moves across 550 frontend ticks (1150 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7574
runtime:
  executable_path: Critical Mass ƒ/Critical Mass
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/critical-mass.hqx
    expected_sha256: ab27f8e4f20687dc285d25abfc87c2e44c9329b123a80aecaebacf0f85ba2539
    expected_size: 108894
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/critical-mass.hqx
    - https://github.com/benletchford/systemless/issues/7574
    license: Freeware
    rights_holder: Steve Budrys / Blind Squirrel Software
    permission: >-
      Freeware distributed in the original Info-Mac archive (critical-mass.hqx,
      April 1993 Home & School Mac collection) for free public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt 3.0 archive containing Critical Mass
      (108,894 bytes, SHA-256
      ab27f8e4f20687dc285d25abfc87c2e44c9329b123a80aecaebacf0f85ba2539).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/critical-mass/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7574
    rights_holder: Steve Budrys / Blind Squirrel Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Critical Mass
      Macintosh freeware application.
    notes: >-
      382-by-304 content-only 68K gameplay capture showing a 6x5 Critical Mass
      match in progress with black player bombs and white computer bombs after a
      corner chain-reaction explosion, excluding the Classic Mac menu bar,
      window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/critical-mass.hqx
- https://github.com/benletchford/systemless/issues/7574
---

Play **Critical Mass** (1992), **Steve Budrys'** classic Macintosh 68K freeware
chain-reaction strategy game from **Blind Squirrel Software**. Take turns
placing bombs on a 6×5 grid against a three-level computer opponent: corner
squares safely hold 1 bomb, edge squares hold 2, and inner squares hold 3.
Exceeding a square's capacity triggers an explosion that captures all adjacent
squares and can set off sweeping chain reactions.

## Getting Started

- Click any empty square or a square containing your own black bombs to place a
  bomb; the computer responds with white bombs.
- Overload a corner (2 bombs), edge (3 bombs), or inner square (4 bombs) to
  explode it and convert neighboring opponent bombs to your color.
- Use the **Level** menu to choose between three AI difficulty levels, or
  **File → New Game** to start a fresh match.
