---
id: geyser-1s41
kind: game
title: Geyser 1s41
summary: >-
  Classic Macintosh color falling-block arcade puzzle game set inside an
  octagonal well over a 3D horizon, featuring rotating polyominoes, erasers, and bonus
  multipliers.
developer: Jean Chanoine
publisher: Jean Chanoine
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 38c12e08f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged geyser-1s41.hqx archive on
      Classic 68K at 800x600. Boots cleanly into the 3-window HUD and 3D-horizon playfield,
      starts level 1 via File -> New Game, and responds to numeric keypad controls (4
      to move left, 5 to rotate) across 815 frontend ticks (1,377 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8379
runtime:
  executable_path: Geyser.1s.41 Folder/Geyser.1s.4
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 917d2ebe92e15939a0d2048a803635e52027714d749f440f51318a13fdd14bb5
    size_bytes: 451138
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/geyser-1s41.hqx
    - https://github.com/benletchford/systemless/issues/8379
    license: Shareware
    rights_holder: Jean Chanoine
    permission: "Author-submitted classic Macintosh shareware ($9.99) distributed via the Info-Mac Archive (From: JChanoine@aol.com, August 1999: \"I would like your organization to distribute the latest installment of geyser.\")."
    notes: >-
      Original BinHex-encoded archive geyser-1s41.hqx (451,138 bytes, SHA-256
      917d2ebe92e15939a0d2048a803635e52027714d749f440f51318a13fdd14bb5) containing Geyser.1s.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 82c6282565e852b6e9fd79989c4730186ddd32e5be747174abf563cd33558d70
    size_bytes: 3927
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8379
    license: Shareware
    rights_holder: Jean Chanoine
    permission: >-
      Fresh Systemless capture from the freely redistributable Geyser 1s41 Info-Mac
      distribution.
    notes: >-
      Classic 68K 574x336 content-only gameplay capture of Geyser 1s41 showing level
      1 after numeric keypad movement and rotation inside the octagonal playfield
      alongside the Level, Erasers, Timer, xBonus, and Lines HUD.
---

![Geyser 1s41 gameplay](https://assets.systemless.org/catalogue/media/sha256/82/82c6282565e852b6e9fd79989c4730186ddd32e5be747174abf563cd33558d70.png)

**Geyser 1s41** (1999) is a classic Macintosh color falling-block arcade puzzle
game by **Jean Chanoine**.

Start a game from the **File** menu to open the octagonal well above a stylized
3D landscape. Guide and rotate descending polyominoes with the numeric keypad,
clear lines to climb levels, and use your erasers and bonus multipliers to push
for a high score.
