---
id: bombs-22
kind: game
title: "Bombs 2.2"
summary: >-
  Classic 1991 Macintosh minesweeper puzzle game by Christer Ericson (Bit by Bit
  Productions) with color graphics, configurable grid sizes, practice mode, and
  countdown timer.
developer: Christer Ericson
publisher: Bit by Bit Productions
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 4c3cbb66b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bombs22.sit archive on
      Classic 68K. Renders the Bit by Bit Productions splash screen, dismisses
      on click, opens File -> New Game to start a 10x10 Moderate board with
      color flag counter (015) and countdown timer (100), and verifies safe tile
      reveals, flood-fill clearing, bomb-reveal game over state, and countdown
      timer progression (100 -> 097) across 325 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9696
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/bombs22.sit
    expected_sha256: b987960297958fa5f35ae233a69808fc8e59653d25662dfe760ffe6faff6f2fa
    expected_size: 94720
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/bombs22.sit
    - https://github.com/benletchford/systemless/issues/9696
    license: Freeware
    rights_holder: Christer Ericson
    permission: >-
      Explicit freeware redistribution grant in the in-app About box: "This
      software is provided free of charge. You may distribute it freely as long
      as no fee is charged and no modifications are done to the program itself."
    notes: >-
      Original StuffIt archive bombs22.sit (94,720 bytes, SHA-256
      b987960297958fa5f35ae233a69808fc8e59653d25662dfe760ffe6faff6f2fa)
      containing the Classic 68K Macintosh application Bombs 2.2 (©1991
      Christer Ericson / Bit by Bit Productions).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bombs-22/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9696
    license: Freeware
    rights_holder: Christer Ericson
    permission: >-
      Captured from the unchanged bombs22.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 219x271 screenshot of Bombs 2.2 running on Classic 68K during
      a 10x10 Moderate game, showing the color flag counter (015), countdown
      timer (097), and partially cleared minefield.
---

![Bombs 2.2 gameplay screenshot showing a 10x10 Moderate minefield with flag counter 015 and countdown timer 097](incoming/bombs-22/screenshot.png)

*Bombs 2.2* is a classic 1991 Macintosh minesweeper puzzle game by **Christer
Ericson** (**Bit by Bit Productions**).

Choose **New Game** (or **Practice Game**) from the **File** menu to start a
timed minefield puzzle, or use **Set Size...** to customize the grid dimensions
and difficulty.
