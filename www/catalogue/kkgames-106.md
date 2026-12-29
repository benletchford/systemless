---
id: kkgames-106
kind: game
title: "KKGames 1.06"
summary: >-
  Classic Macintosh 68K 256-color collection of five educational games for
  children by Kurt Kaufman: WordSpell, MosaicPatterns, ColorShapes,
  Five-In-A-Row, and PlayNotes.
developer: Kurt Kaufman
publisher: Kurt Kaufman
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "KKGames 1.06 Folder/KKGames 1.06"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: ccd51cb5b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged kkgames-106.hqx archive
      on Classic 68K (KKGames 1.06 Folder/KKGames 1.06). Boots cleanly to the
      5-game launcher menu, opens Five-In-A-Row, places a blue player marker
      on square 11 matching the initial 5+6 dice roll, and re-rolls the dice
      to 2 and 6 across 415 frontend ticks (1,005 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9070
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/kkgames-106.hqx
    expected_sha256: 5b4c8f0eb4fc02c8aba217420f70e6b5609018e70e576a38f24116aa78ec5356
    expected_size: 813651
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/kkgames-106.hqx
    - https://github.com/benletchford/systemless/issues/9070
    license: Freeware (Kurt Kaufman / Info-Mac)
    rights_holder: Kurt Kaufman
    permission: >-
      Freely redistributable freeware release submitted by the author to the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive kkgames-106.hqx (813,651 bytes, SHA-256
      5b4c8f0eb4fc02c8aba217420f70e6b5609018e70e576a38f24116aa78ec5356),
      containing KKGames 1.06 Folder/KKGames 1.06.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/kkgames-106/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9070
    license: Freeware (Kurt Kaufman / Info-Mac)
    rights_holder: Kurt Kaufman
    permission: >-
      Captured from the unchanged kkgames-106.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 512x342 gameplay screenshot of Five-In-A-Row inside KKGames
      1.06 after placing a blue marker on square 11 and rolling the dice.
---

**KKGames 1.06** is a 1998 Classic Macintosh 256-color collection of five
educational games for children by Kurt Kaufman.

It includes **WordSpell** (form words from draggable letters),
**MosaicPatterns** (design 256-color stained-glass patterns), **ColorShapes**
(arrange geometric shapes into pictures), **Five-In-A-Row** (roll two dice and
practice addition and subtraction to place markers for 1–4 players), and
**PlayNotes** (play an on-screen piano keyboard with musical staff notation).

![KKGames 1.06 gameplay](incoming/kkgames-106/screenshot.png)
