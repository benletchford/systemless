---
id: classic-tennis
kind: game
title: Classic Tennis
summary: >-
  Classic 1988 Macintosh color arcade tennis game by Gary Dauphin (music by Mark
  LeBlanc) pitting you against the computer with mouse-controlled court
  movement, dynamic ball return angles, and match saving.
developer: Gary Dauphin
year: 1988
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: b7637aac4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged classictennis.cpt archive
      on Classic 68K. Verified boot to the opening HonorWare/instructions splash
      screen, clicking Okay to enter the color tennis court, mouse-controlled
      player movement across the baseline, File menu (Save..., Load Saved Game,
      Quit), clicking on the court to start a live serve with the ball in
      flight, and live scoreboard updates (Vis: 15, You: 0) across 625 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9742
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/classictennis.cpt
    expected_sha256: 5bdbbc1ada9fc448f3bb99cf547c01217cc9528d5c897e9fcc1f3a0ab62b10b3
    expected_size: 402944
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/classictennis.cpt
    - https://github.com/benletchford/systemless/issues/9742
    license: Freeware (HonorWare)
    rights_holder: Gary Dauphin
    permission: >-
      HonorWare / free redistribution grant as stated on the opening splash
      screen ("This program is 'HonorWare.' If you like it, please send $10 to
      Gary Dauphin, 334 Markham Drive, Slidell, LA, 70458 USA. You may
      distribute this program freely, as long as you don't sell it."), freely
      archived on ftp.funet.fi.
    notes: >-
      Original Compact Pro archive classictennis.cpt (402,944 bytes, SHA-256
      5bdbbc1ada9fc448f3bb99cf547c01217cc9528d5c897e9fcc1f3a0ab62b10b3)
      containing the Classic 68K Macintosh application Classic Tennis v2.00 by
      Gary Dauphin with music by Mark LeBlanc.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/classic-tennis/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9742
    license: Freeware (HonorWare)
    rights_holder: Gary Dauphin
    permission: >-
      Captured from the unchanged classictennis.cpt archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 571x398 screenshot of Classic Tennis v2.00 running on Classic
      68K showing a live serve in mid-air on the color tennis court with crowd,
      umpire, and scoreboard.
---

![Classic Tennis v2.00 gameplay screenshot showing a live serve on the color tennis court](incoming/classic-tennis/screenshot.png)

*Classic Tennis* (version 2.00, 1988) is a classic Macintosh color arcade tennis
game by Gary Dauphin with music by Mark LeBlanc. You play from the bottom of the
court against a computer opponent who serves from the far baseline; move your
player with the mouse and angle your returns depending on where the ball strikes
your racket as the pace accelerates with your skill.
