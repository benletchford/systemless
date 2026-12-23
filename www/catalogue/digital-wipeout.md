---
id: digital-wipeout
kind: game
title: Digital Wipeout 4.2
summary: >-
  1999 classic Macintosh math puzzle game by John & Daniel Mauro (John Mauro
  Software) where players roll three dice and combine their values to wipe out
  numbers on a 64-tile board.
developer: John & Daniel Mauro (John Mauro Software)
publisher: John Mauro Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: ffd4dbbb2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged digital-wipeout-42.hqx
      archive on 68K (Digital Wipeout/Digital Wipeout). Verifies dismissing
      the shareware notice, starting a new game via the Player 1 setup dialog,
      rolling three dice (6, 1, 6), wiping out tile 36 (6 x 6 x 1) in Player
      1's color, and incrementing Player 1's score (0 -> 1), with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8856
runtime:
  executable_path: Digital Wipeout/Digital Wipeout
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/digital-wipeout-42.hqx
    expected_sha256: 762c5e3223241d7624cc71c8529b48dbc164d9c47092d68acfc980b170db1271
    expected_size: 1957886
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/digital-wipeout-42.hqx
    - https://github.com/benletchford/systemless/issues/8856
    license: Shareware (freely redistributable unregistered version)
    rights_holder: John Mauro Software
    permission: >-
      Submitted directly by the author John Mauro (maurojc@kagi.com, John
      Mauro Software) to the Info-Mac archive with an explicit redistribution
      grant: "Please feel free to distribute unregistered versions of my
      programs to any interested users."
    notes: >-
      Original BinHex archive digital-wipeout-42.hqx (1,957,886 bytes, SHA-256
      762c5e3223241d7624cc71c8529b48dbc164d9c47092d68acfc980b170db1271).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/digital-wipeout/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8856
    license: Shareware (freely redistributable unregistered version)
    rights_holder: John Mauro Software
    permission: >-
      Captured from the unchanged digital-wipeout-42.hqx archive running in
      Systemless.
---

![Digital Wipeout 4.2 gameplay](incoming/digital-wipeout/screenshot.png)

**Digital Wipeout 4.2** is a 1999 classic Macintosh math puzzle game by John
& Daniel Mauro (John Mauro Software). Up to eight human or computer players
roll three dice and use arithmetic combinations to wipe out numbers on a
64-tile board, with configurable timers, difficulty levels, and sound effects.
