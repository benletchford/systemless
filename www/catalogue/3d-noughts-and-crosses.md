---
id: 3d-noughts-and-crosses
kind: game
title: "3D Noughts & Crosses 0.4"
summary: >-
  Classic 1990 Macintosh 4x4x4 three-dimensional tic-tac-toe board game by Mark
  Dunlop and Guy Argo (P.D.B. Software) featuring three computer difficulty
  levels.
developer: Mark Dunlop and Guy Argo
publisher: P.D.B. Software
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 08510b3da
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 3dtictac.sit archive on
      Classic 68K. Renders the P.D.B. Software splash screen, dismisses on
      click, selects "Hard & Fast" difficulty, and verifies three player X
      placements across multiple 3D board planes with computer AI O
      counter-moves across 655 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9698
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/3dtictac.sit
    expected_sha256: 45d6156eefaa54a4bfbd78a7feb529b47d930c51ea5d45e5163062a2ac6a322c
    expected_size: 55101
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/3dtictac.sit
    - https://github.com/benletchford/systemless/issues/9698
    license: Shareware
    rights_holder: Mark Dunlop and Guy Argo (P.D.B. Software)
    permission: >-
      Explicit shareware redistribution grant on the startup splash screen:
      "This application is not free. You may distribute it freely, but if you
      decide you wish to keep the software you must send a cheque for UK£10,
      ECU15, or US$20 made payable to: P.D.B Software".
    notes: >-
      Original StuffIt archive 3dtictac.sit (55,101 bytes, SHA-256
      45d6156eefaa54a4bfbd78a7feb529b47d930c51ea5d45e5163062a2ac6a322c)
      containing the Classic 68K Macintosh application 3D Noughts & Crosses
      version 0.4 (©1990 Mark Dunlop & Guy Argo / P.D.B. Software).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-noughts-and-crosses/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9698
    license: Shareware
    rights_holder: Mark Dunlop and Guy Argo (P.D.B. Software)
    permission: >-
      Captured from the unchanged 3dtictac.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 446x308 screenshot of 3D Noughts & Crosses 0.4 running on
      Classic 68K in Hard & Fast mode, showing three player X marks and three
      computer O counter-moves across the 4x4x4 stacked board planes.
---

![3D Noughts & Crosses 0.4 gameplay screenshot showing player X marks and computer O counter-moves on the 4x4x4 3D board](incoming/3d-noughts-and-crosses/screenshot.png)

*3D Noughts & Crosses 0.4* is a classic 1990 Macintosh 4×4×4 three-dimensional
tic-tac-toe board game by **Mark Dunlop** and **Guy Argo** (**P.D.B.
Software**).

Click the splash screen to start, choose one of three computer difficulty levels
(**Hard & Fast**, **Harder**, or **Impossible & Slow**), and click any square on
the four stacked 4×4 planes to place your mark and race the computer to four in
a row.
