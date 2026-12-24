---
id: word-find-15
kind: game
title: Word Find 1.5
summary: >-
  1998 Classic Macintosh word search puzzle generator and game by Brett C.
  Helbig with customizable grid sizes, directions, fonts, and answer key
  highlighting.
developer: Brett C. Helbig
publisher: Brett C. Helbig
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: Word Find v1.5/Word Find
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 27cf39915
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged word-find-15.hqx archive
      on 68K (Word Find v1.5/Word Find). Boots cleanly to the splash screen,
      opens the word list editor on click, accepts typed words (MAC, PUZZLE,
      GAME), generates a 20x20 word search grid via Options -> Generate Puzzle,
      and circles all hidden words via Options -> Show Answers across 580
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8960
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word-find-15.hqx
    expected_sha256: 773fbb91974b02946c79452a609679ae6d9dd5399cdd03cc425d0ac519863744
    expected_size: 158783
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word-find-15.hqx
    - https://github.com/benletchford/systemless/issues/8960
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Brett C. Helbig
    permission: >-
      Author-submitted release uploaded directly to the Info-Mac archive by
      Brett C. Helbig (bhelbig@gorca.com).
    notes: >-
      Original BinHex-encoded archive word-find-15.hqx (158,783 bytes, SHA-256
      773fbb91974b02946c79452a609679ae6d9dd5399cdd03cc425d0ac519863744),
      containing Word Find v1.5.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/word-find-15/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8960
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Brett C. Helbig
    permission: >-
      Captured from the unchanged word-find-15.hqx archive running in
      Systemless.
---

![Word Find 1.5 gameplay](incoming/word-find-15/screenshot.png)

**Word Find 1.5** is a 1998 Classic Macintosh word search puzzle game and
generator by Brett C. Helbig. Enter your own list of words, customize the grid
size, font, and hidden-word directions, generate a fresh puzzle, and toggle
**Show Answers** to reveal every hidden word in the grid.
