---
id: abaccus-15
kind: game
title: Abaccus 1.5
summary: >-
  Classic 1995 68k Macintosh shareware 5x5 word-guessing puzzle game by
  Jean-François Pautex featuring color-coded grid feedback, timed rounds, and
  multi-level play.
developer: Jean-François Pautex
publisher: Jean-François Pautex
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 00f2a2e99
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged abaccus-15.hqx archive on
      Classic 68K (Abaccus 1.5 ƒ/Abaccus 1.5). Verifies dismissing the startup
      shareware registration dialog (Not yet), clicking the start button on the
      Abaccus démo title screen, entering the 5x5 word-grid board (Grille 1,
      Niveau: 1), and submitting live keyboard input (apple + Return) with
      board state update, row cursor advance, and feedback message across 490
      frontend ticks (1,090 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8500
runtime:
  executable_path: Abaccus 1.5 ƒ/Abaccus 1.5
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/abaccus-15.hqx
    expected_sha256: 1f89e544d47c1fd8050c73b9730effb1afd38df3bb55c98f2e986dcb606bc1a3
    expected_size: 633271
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/abaccus-15.hqx
    - https://github.com/benletchford/systemless/issues/8500
    license: Shareware
    rights_holder: Jean-François Pautex
    permission: >-
      Explicitly labeled "Abaccus demo version" / "Abaccus limited version"
      ($20 / 100 FF shareware registration) in the in-app startup dialog and
      distributed publicly through the Info-Mac archive.
    notes: >-
      Original BinHex archive abaccus-15.hqx (633,271 bytes, SHA-256
      1f89e544d47c1fd8050c73b9730effb1afd38df3bb55c98f2e986dcb606bc1a3)
      containing the Classic 68K Abaccus 1.5 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/abaccus-15/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8500
    license: Shareware
    rights_holder: Jean-François Pautex
    permission: >-
      Captured from the unchanged abaccus-15.hqx archive running in Systemless.
---

![Abaccus 1.5 gameplay](incoming/abaccus-15/gameplay.png)

**Abaccus 1.5** is a 1995 classic 68k Macintosh shareware word-guessing puzzle
game by Jean-François Pautex. Players deduce hidden five-letter words across a
5×5 grid using color-coded row feedback and timed rounds, with the unregistered
demo edition offering 25 playable words.
