---
id: macman-classic-pro
kind: game
title: Macman Classic Pro 1.0
summary: >-
  Classic 68K Macintosh shareware Pac-Man arcade game by John Butler featuring
  the full maze, four ghosts, cherries, customizable controls, and a Hall of Fame.
developer: John Butler
publisher: John Butler
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9e1a837db
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Macman ƒ.sit archive
      (Macman ƒ/Macman Classic Pro 1.0) on 68K at 8-bit color depth (640x480).
      Boots cleanly to the splash dialog, dismisses to the menu bar, starts a
      new game via File -> New Game, and navigates the maze with Right and Up
      arrow keys, eating dots and advancing the score from 0 to 210 across 500
      frontend ticks (1,067 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7957
runtime:
  executable_path: Macman ƒ/Macman Classic Pro 1.0
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/Macman%20%C6%92.sit
    expected_sha256: 2a321064e65a6130a295c738cb33785939a30b96b55ce239652c8d70b2368af6
    expected_size: 45752
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/m/
    - https://www.vintageapplemac.com/files/games/Macman%20%C6%92.sit
    - https://github.com/benletchford/systemless/issues/7957
    license: Shareware
    rights_holder: John Butler
    permission: >-
      Original shareware distribution by John Butler. The in-application
      shareware notice (dialog 130) identifies Macman Classic Pro as shareware
      with a $10 U.S. registration fee if kept.
    notes: >-
      Original StuffIt archive containing Macman ƒ/Macman Classic Pro 1.0
      (68K application, creator JB04; 45,752 bytes, SHA-256
      2a321064e65a6130a295c738cb33785939a30b96b55ce239652c8d70b2368af6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macman-classic-pro/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7957
    rights_holder: John Butler
    permission: >-
      Fresh Systemless capture from the freely redistributable Macman Classic
      Pro 1.0 Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only 68K 8-bit gameplay capture showing the full maze,
      four ghosts, cherry bonus, reserve lives, and active score (210) after
      eating dots along the bottom and right corridors, excluding the Classic
      Mac menu bar and framing.
references:
- https://www.vintageapplemac.com/software/games/m/
- https://www.vintageapplemac.com/files/games/Macman%20%C6%92.sit
- https://github.com/benletchford/systemless/issues/7957
---

Macman Classic Pro 1.0 is a 1993 Classic Macintosh shareware Pac-Man arcade game
by John Butler. Guide Macman through the classic maze, eat dots and power
pellets, avoid the four ghosts, and chase high scores in the Hall of Fame.

![Macman Classic Pro 1.0 gameplay](incoming/macman-classic-pro/gameplay.png)

Click the splash screen to dismiss it, then choose **File -> New Game** to start
playing. Move with the arrow keys (or customize controls under **Options**).
