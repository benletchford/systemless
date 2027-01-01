---
id: quo-vadis
kind: game
title: Quo Vadis
summary: >-
  Classic 1991 Macintosh sliding-block puzzle (Klotski) by Andrea Pellizzon
  where you maneuver the large black square out through the bottom exit.
developer: Andrea Pellizzon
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
    systemless_version: 54f3a7f08
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged quovadis.cpt archive on
      Classic 68K. Verified boot to the Quo Vadis window, About dialog
      (Andrea Pellizzon, 23/01/91), Help -> Rules dialog, File -> New Game
      drawing the 10-piece sliding-block board, five consecutive drag-and-drop
      tile moves across 355 frontend ticks with zero budget-exhausted frames,
      and Moves -> Back enabling after moves.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9753
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/quovadis.cpt
    expected_sha256: 923517ec79aef4e9fffa6461e3920942ab8ef93aa41a2e910e8add6c57a5b069
    expected_size: 56704
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/quovadis.cpt
    - https://github.com/benletchford/systemless/issues/9753
    license: Freeware
    rights_holder: Andrea Pellizzon
    permission: >-
      Freeware sliding-block puzzle written by Andrea Pellizzon at the
      Dipartimento di Matematica Pura ed Applicata di Padova (Italy) on
      23/01/91, freely archived on ftp.funet.fi.
    notes: >-
      Original Compact Pro archive quovadis.cpt (56,704 bytes, SHA-256
      923517ec79aef4e9fffa6461e3920942ab8ef93aa41a2e910e8add6c57a5b069)
      containing the Classic 68K Macintosh application Quo Vadis.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/quo-vadis/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9753
    license: Freeware
    rights_holder: Andrea Pellizzon
    permission: >-
      Captured from the unchanged quovadis.cpt archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Quo Vadis running on Classic 68K after
      starting a new game and sliding five tiles to open space beneath the
      large black square.
---

![Quo Vadis gameplay screenshot showing the sliding-block puzzle mid-game](incoming/quo-vadis/screenshot.png)

*Quo Vadis* (1991) is a classic Macintosh implementation of the 10-piece
Klotski sliding-block puzzle by Andrea Pellizzon. Choose **File → New Game**
to set up the board, drag tiles to clear a path, and guide the large black
square down through the exit at the bottom of the frame. The **Moves** menu
supports stepping **Back** and **Forward** through your move history, and the
**Help** menu includes **Rules**, **Hints**, and a **Solution**.
