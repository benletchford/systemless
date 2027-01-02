---
id: bert-11
kind: game
title: "Bert 1.1"
summary: >-
  Classic Macintosh Q*Bert-style isometric arcade game by Ingemar Ragnemalm
  where you hop across a pyramid of cubes to change their color while dodging
  bouncing hazards.
developer: Ingemar Ragnemalm
publisher: Ingemar Ragnemalm
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: faf2d3145
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bert-11.hqx BinHex
      archive on Classic 68K (executable Bert 1.1 Folder/Bert 1.1). Verified
      startup into the title screen, starting a new game from the Game menu,
      diagonal hopping across the isometric pyramid using numeric keypad
      controls (1, 2, 4, 5), flipping cubes to the target pattern, score
      increments from 0 to 4, and enemy spawning across 318 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9858
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bert-11.hqx
    expected_sha256: f80c911e06d35be898073db9f36d09e94df3e2793188e9397ae925b4b3d47e1e
    expected_size: 313150
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/bert-11.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9858
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Freely redistributable shareware submitted directly by author Ingemar
      Ragnemalm (ingemar@lysator.liu.se) to the public Info-Mac Macintosh
      arcade games archive (info-mac/game/arc/bert-11.hqx), part of Ingemar's
      Shareware Pack #2.
    notes: >-
      Original BinHex archive bert-11.hqx (313,150 bytes, SHA-256
      f80c911e06d35be898073db9f36d09e94df3e2793188e9397ae925b4b3d47e1e)
      containing the Classic 68K Bert 1.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bert-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9858
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Captured from the unchanged bert-11.hqx archive running in Systemless on
      Classic 68K.
    notes: >-
      524-by-348 content-only screenshot of Bert 1.1 running on Classic 68K,
      showing Bert hopping across the isometric pyramid with four flipped
      cubes, a bouncing purple enemy ball, spinning escape disks, and the
      Score/Lives/Level HUD.
---

![Bert 1.1 gameplay screenshot showing Bert hopping across the isometric pyramid with flipped cubes, a bouncing purple enemy ball, and the score HUD](incoming/bert-11/screenshot.png)

*Bert 1.1* ("The Rise and Fall of a Swedish Politician") is a Classic
Macintosh Q\*Bert-style arcade game by Ingemar Ragnemalm.

Choose **Game -> New game** (or press **Command-N**) to begin, then use the
numeric keypad keys **1**, **2**, **4**, and **5** (customizable under
**Game -> Set keys...**) to hop diagonally across the pyramid, flip every cube
to the target pattern, and ride the spinning disks to escape hazards.
