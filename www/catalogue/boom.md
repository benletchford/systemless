---
id: boom
kind: game
title: BOOM 1.1
summary: >-
  Classic Macintosh Bomberman-meets-Doom arcade action game by Federico
  Filipponi where you blast through 80 maze levels of destructible blocks and
  patrolling monsters.
developer: Federico Filipponi (Factor Software)
publisher: Factor Software
year: 1997
architectures:
- 68k
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9d9dcebd4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged BOOM ƒ.sit archive
      (BOOM ƒ/BOOM 1.1) on PowerPC at 640x480 in 256-color mode (screen_depth: 8).
      Dismisses the shareware reminder via Not Yet, starts Level 01 via NEW GAME,
      moves right, places a lit bomb with Control, and moves left with active
      countdown timer (01:00 to 00:55) and patrolling enemies across 900 frontend
      ticks (901 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7947
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9d9dcebd4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged BOOM ƒ.sit archive
      (BOOM ƒ/BOOM 1.1) on classic 68K at 640x480 in 256-color mode (screen_depth: 8).
      Dismisses the shareware reminder via Not Yet, starts Level 01 via NEW GAME,
      moves right, places a lit bomb with Control, and moves left with active
      countdown timer (01:00 to 00:56) and patrolling enemies across 1,080 frontend
      ticks (1,680 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7947
runtime:
  executable_path: BOOM ƒ/BOOM 1.1
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/BOOM%20%C6%92.sit
    expected_sha256: a82d41b4ba6c3cb64a2c65e793a3a795cdb9f5d3ca21b9b7d525657bb480c41d
    expected_size: 1999528
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/b/
    - https://www.vintageapplemac.com/files/games/BOOM%20%C6%92.sit
    - https://github.com/benletchford/systemless/issues/7947
    license: Shareware
    rights_holder: Federico Filipponi (Factor Software)
    permission: >-
      Unchanged original Macintosh StuffIt shareware archive of BOOM 1.1. The
      bundled documentation allows free redistribution of the unchanged software
      and accompanying documentation.
    notes: >-
      Original StuffIt archive containing BOOM 1.1 (fat 68K/PPC application),
      level data, music, documentation, and registration files (1,999,528 bytes,
      SHA-256 a82d41b4ba6c3cb64a2c65e793a3a795cdb9f5d3ca21b9b7d525657bb480c41d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/boom/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7947
    rights_holder: Federico Filipponi (Factor Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable BOOM 1.1
      Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture of Level 01 showing the
      player, a lit bomb beside a destructible block, patrolling enemies, coins,
      and the left-hand HUD, excluding the Classic Mac menu bar and window chrome.
references:
- https://www.vintageapplemac.com/software/games/b/
- https://www.vintageapplemac.com/files/games/BOOM%20%C6%92.sit
- https://github.com/benletchford/systemless/issues/7947
---

BOOM 1.1 is a 1997 Classic Macintosh shareware arcade action game by Federico
Filipponi (Factor Software) that blends Bomberman maze gameplay with Doom-style
monsters and weapons.

![BOOM 1.1 Level 01 gameplay](incoming/boom/gameplay.png)

Dismiss the shareware reminder with **Not Yet**, then click **NEW GAME** to
enter Level 01. Move with the arrow keys and press **Control** to drop bombs.
