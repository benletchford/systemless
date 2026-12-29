---
id: five-dice
kind: game
title: Five Dice 2.2
summary: >-
  Classic 68K Macintosh color and sound Yahtzee-style dice game by Tim Bobo
  (Image Works Plus Software) supporting single, double, and triple scorecards for 1 to
  3 players.
developer: Tim Bobo (Image Works Plus Software)
publisher: Image Works Plus Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: d492dbadb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-dice-22.hqx archive on
      classic 68K at 800x600. Selects a 1-player normal game, confirms the Player 1 name
      dialog, rolls five dice (1, 1, 3, 6, 5), holds die 1, rolls again (5, 1, 3, 6, 5),
      and scores Aces (1, updating TOP TOTAL, Final Total, and Grand Total) across 532
      frontend ticks (1,132 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8361
runtime:
  executable_path: Five Dice 2.2 ƒ/Five Dice 2.2c
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 06990e893537689ae07fe97091267ab963a132c976e34984851559ba7bed3fc8
    size_bytes: 1067720
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/five-dice-22.hqx
    - https://github.com/benletchford/systemless/issues/8361
    license: Freeware
    rights_holder: Tim Bobo / Image Works Plus Software
    permission: >-
      Author-submitted classic Macintosh freeware distributed via the Info-Mac
      Archive by Tim Bobo / Image Works Plus Software (tim.bobo@chysalis.org).
    notes: >-
      Original BinHex-encoded archive five-dice-22.hqx (1,067,720 bytes, SHA-256
      06990e893537689ae07fe97091267ab963a132c976e34984851559ba7bed3fc8) containing Five
      Dice 2.2 ƒ/Five Dice 2.2c.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ee2db3f77eff901c35c09948f90d391169a49771889c73ca491c73a5531035ea
    size_bytes: 5793
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8361
    license: Freeware
    rights_holder: Tim Bobo / Image Works Plus Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Five Dice 2.2 Info-Mac
      freeware distribution.
    notes: >-
      Classic 68K 513x297 content-only gameplay capture of Five Dice 2.2c after
      rolling and scoring Aces in a 1-player normal game.
---

![Five Dice 2.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/ee/ee2db3f77eff901c35c09948f90d391169a49771889c73ca491c73a5531035ea.png)

**Five Dice 2.2** is a classic 68K Macintosh color and sound Yahtzee-style dice
game by **Tim Bobo** (**Image Works Plus Software**). It supports 1 to 3 players
and single (normal), double, or triple scorecards.

Choose the number of players and game mode on startup, enter each player's name,
click **ROLL** to toss the five dice, click individual dice to hold them between
rolls, and click a scorecard row to record your score.
