---
id: laserchase
kind: game
title: LaserChase!
summary: >-
  Classic 1992 Macintosh two-player light-cycle arena game by Knut Mork
  featuring configurable keyboard controls, speed boost, ten speed settings, and
  Normal, Maze, Letters, Clear, and HyperCube modes.
developer: Knut Mork
year: 1992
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
    systemless_version: 84e51ee15
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged laserchase.sit archive on
      Classic 68K. Verified boot to the opening Shareware splash screen, click
      dismissal to the title and scoreboard screen, Options menu (Normal, Maze,
      Letters, Clear, HyperCube), Speed menu (0-9), File -> Set Commands dialog
      (W/A/S/D + Q for Player 1 and I/J/K/L + U for Player 2), and File -> Go
      launching a live round with obstacles, laser trails, and score updates
      across 218 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9737
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/laserchase.sit
    expected_sha256: 3a25c6f02d82d22007c89d27625e354460c255748337b054911840de0c561301
    expected_size: 25344
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/laserchase.sit
    - https://github.com/benletchford/systemless/issues/9737
    license: Shareware
    rights_holder: Knut Mork
    permission: >-
      Shareware distribution as stated on the opening splash screen ("LaserChase!
      The Celebrated Strategy Game! written by Knut Mork ... Send $15.00 or 100
      NOK (if in Norway) to Svenstuveien 6A, 0389 OSLO 3, NORWAY"), freely
      archived on ftp.funet.fi.
    notes: >-
      Original StuffIt archive laserchase.sit (25,344 bytes, SHA-256
      3a25c6f02d82d22007c89d27625e354460c255748337b054911840de0c561301)
      containing the Classic 68K Macintosh application LaserChase! v1.2 by Knut
      Mork.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/laserchase/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9737
    license: Shareware
    rights_holder: Knut Mork
    permission: >-
      Captured from the unchanged laserchase.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 800x580 screenshot of LaserChase! v1.2 running on Classic 68K
      showing a live arena round with obstacles and player laser trails.
---

![LaserChase! v1.2 gameplay screenshot showing a live arena round with obstacles and player laser trails](incoming/laserchase/screenshot.png)

*LaserChase! v1.2* is a 1992 Macintosh shareware two-player light-cycle arena
game by **Knut Mork**.

Click past the opening splash screen and choose **File → Go** (`⌘G`) to launch a
round. Player 1 steers with `W`/`A`/`S`/`D` (`Q` for Speed Boost) and Player 2
steers with `I`/`J`/`K`/`L` (`U` for Speed Boost); all keys can be customized
under **File → Set Commands…**. Use the **Options** menu to switch between
`Normal`, `Maze`, `Letters`, `Clear`, and `HyperCube` arenas, and the **Speed**
menu (`⌘0`–`⌘9`) to adjust the pace.
