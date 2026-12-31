---
id: american-hangman-202
kind: game
title: "American Hangman 2.0.2"
summary: >-
  Colorful Macintosh educational word-guessing game by Ken Winograd and
  Space-Time Associates themed around U.S. Presidents and States, featuring
  clickable letter tiles, customizable color themes, and western gallows
  artwork.
developer: Ken Winograd
publisher: Space-Time Associates
year: 2002
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "AmericanHangman-v2.02"
  screen_size:
  - 800
  - 600
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: d49a755c6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged american-hangman-202.hqx
      archive on PowerPC at 800x600 8-bit color. Boots cleanly to the
      American Hangman Presidents category board, responds to clicking letters
      (A, E, R, S, T), reveals matching letters in the red puzzle bar, marks
      guessed letter tiles, and draws the western scene across 475 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9642
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/american-hangman-202.hqx
    expected_sha256: f30b79c81f741c2970cb9f8c46a7ca9ab93a66f14f55c84e65f8be825068412c
    expected_size: 1298049
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/american-hangman-202.hqx
    - https://github.com/benletchford/systemless/issues/9642
    license: Shareware (Info-Mac)
    rights_holder: Ken Winograd / Space-Time Associates
    permission: >-
      Author-submitted shareware release to the Info-Mac Archive by Ken
      Winograd (Space-Time Associates), freely redistributable as the intact
      unregistered shareware package.
    notes: >-
      Original BinHex-encoded archive american-hangman-202.hqx (1,298,049
      bytes, SHA-256
      f30b79c81f741c2970cb9f8c46a7ca9ab93a66f14f55c84e65f8be825068412c)
      containing American Hangman 2.0.2 (Presidents and States) for PowerPC
      Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/american-hangman-202/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9642
    license: Shareware (Info-Mac)
    rights_holder: Ken Winograd / Space-Time Associates
    permission: >-
      Captured from the unchanged american-hangman-202.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x580 screenshot of American Hangman 2.0.2 running on
      PowerPC showing the Presidents category puzzle in progress after
      guessing A, E, R, S, and T.
---

![American Hangman 2.0.2 gameplay screenshot showing the Presidents category puzzle with revealed letters and western scene](incoming/american-hangman-202/screenshot.png)

*American Hangman 2.0.2* (*Presidents and States*) is a classic Macintosh
educational word-guessing game created by **Ken Winograd** (**Space-Time
Associates**).

Click any letter tile along the bottom row (or type on the keyboard) to guess
letters in the hidden U.S. President or State name. Use the **Words** menu to
switch between Presidents and States categories, or click the color swatches on
the right to customize the board theme.
