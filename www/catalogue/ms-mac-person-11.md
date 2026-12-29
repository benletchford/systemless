---
id: ms-mac-person-11
kind: game
title: Ms. MacPerson 1.1
summary: >-
  1997 Graphica Industria 3D-rendered classic Macintosh arcade maze game by
  Tom Lakovic, Matt Pearson, and Romeo Lakovic paying homage to Ms. Pac-Man.
developer: Tom Lakovic, Matt Pearson & Romeo Lakovic
publisher: Graphica Industria
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 4ef9b7ef0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ms-mac-person-11.hqx
      archive on classic 68K (Ms. MacPerson ƒ/Ms.MacPerson 1.1). Verifies
      booting through the animated Graphica Industria intro to the title screen,
      opening the About screen, starting a new game via n, and moving through
      the maze with arrow keys eating pellets (score rising from 0 to 120) with
      all four ghosts active and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8549
runtime:
  executable_path: Ms. MacPerson ƒ/Ms.MacPerson 1.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/ms-mac-person-11.hqx
    expected_sha256: b850051ae25b9634318e524e2e2ca696392dfa4b9d89d386b9114ff5e8065dad
    expected_size: 6657895
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/ms-mac-person-11.hqx
    - https://github.com/benletchford/systemless/issues/8549
    license: Shareware (freely redistributable)
    rights_holder: Tom Lakovic / Graphica Industria
    permission: >-
      Submitted directly by author Tom Lakovic (lakovic@graphicaindustria.com)
      to the Info-Mac archive as $15 US shareware demo.
    notes: >-
      Original BinHex archive ms-mac-person-11.hqx (6,657,895 bytes, SHA-256
      b850051ae25b9634318e524e2e2ca696392dfa4b9d89d386b9114ff5e8065dad).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ms-mac-person-11/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8549
    license: Shareware (freely redistributable)
    rights_holder: Tom Lakovic / Graphica Industria
    permission: >-
      Captured from the unchanged ms-mac-person-11.hqx archive running in
      Systemless.
---

![Ms. MacPerson 1.1 gameplay](incoming/ms-mac-person-11/gameplay.png)

**Ms. MacPerson 1.1** is a 1997 classic Macintosh arcade maze game by Tom
Lakovic, Matt Pearson, and Romeo Lakovic (Graphica Industria), featuring
3D-rendered sprites, custom music and sound effects, and intermissions inspired
by Ms. Pac-Man. Navigate the maze, collect pellets and fruit, and evade the
four pursuing ghosts.
