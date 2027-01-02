---
id: wallrunners-20
kind: game
title: "WallRunners 2.0"
summary: >-
  Classic Macintosh Tron-style lightcycle arcade game by Cinnamon GameSoft
  where two bikes race head-to-head leaving solid trails and firing wall-clearing
  missiles to entrap their opponent.
developer: Cinnamon GameSoft
publisher: Cinnamon GameSoft
year: 1997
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
      Native headless ci-test replay of the unchanged wallrunners-20.hqx BinHex
      archive on Classic 68K. Verified startup shareware dialog, dismissing OK
      into the Results window, starting Game 1 from the File menu, and
      interactive lightcycle steering alongside the AI opponent across 849
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9864
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/wallrunners-20.hqx
    expected_sha256: 74817e5212576104c9bc8e292fa2cf6600b904eccf912438f8e8c805b71573fe
    expected_size: 95971
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/wallrunners-20.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/00game-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9864
    license: Shareware
    rights_holder: Cinnamon GameSoft
    permission: >-
      Freely redistributable shareware submitted directly by author Dustyn K.
      (DustynK@aol.com, Cinnamon GameSoft) to the public Info-Mac Macintosh
      games archive (info-mac/game/wallrunners-20.hqx).
    notes: >-
      Original BinHex archive wallrunners-20.hqx (95,971 bytes, SHA-256
      74817e5212576104c9bc8e292fa2cf6600b904eccf912438f8e8c805b71573fe)
      containing the Classic 68K WallRunners 2.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/wallrunners-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9864
    license: Shareware
    rights_holder: Cinnamon GameSoft
    permission: >-
      Captured from the unchanged wallrunners-20.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      600-by-400 content-only screenshot of WallRunners 2.0 running on Classic
      68K, showing both lightcycles racing and turning across the arena.
---

![WallRunners 2.0 gameplay screenshot showing both lightcycles racing and turning across the arena](incoming/wallrunners-20/screenshot.png)

*WallRunners 2.0* ("The Simply Challenging Game") is a Classic Macintosh
Tron-style lightcycle arcade game by Cinnamon GameSoft.

Pilot your bike against the computer AI or a second human player, leaving a
solid wall wherever you go, and use your single wall-clearing missile to
escape tight traps. Choose **File -> New Game** to start a match and customize
keys or toggle Strict Play under the **Options** menu.
