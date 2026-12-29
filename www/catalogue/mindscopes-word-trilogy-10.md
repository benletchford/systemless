---
id: mindscopes-word-trilogy-10
kind: game
title: Mindscope's Word Trilogy 1.0
summary: >-
  Classic 68k Macintosh shareware word-puzzle collection by Jesse C. Wood and
  Edward M. Wood (Mindscope Software) featuring three fast-paced letter-grid
  modes: Scrolling Challenge, Under the Red, and Red-Line-Fever.
developer: Jesse C. Wood & Edward M. Wood (Mindscope Software)
publisher: Mindscope Software
year: 1999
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
    systemless_version: 0393d6f73
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      mindscopes-word-trilogy-10.hqx archive on Classic 68K
      (Mindscope's Word Trilogy/Mindscope's Word Trilogy). Verifies dismissing
      the Welcome shareware dialog, advancing past the splash screen and
      registration/serial notices, selecting Scrolling Challenge from the
      three-mode launcher, waiting out the 10-second shareware delay, entering
      Level 1, and live mouse-click tile selection on the scrolling 5x8 letter
      grid across 1,392 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8496
runtime:
  executable_path: Mindscope's Word Trilogy/Mindscope's Word Trilogy
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/mindscopes-word-trilogy-10.hqx
    expected_sha256: e88704dfd64ca57c48b5a15f1428259550deec842e78be62295a787774a9f843
    expected_size: 4007000
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/word/mindscopes-word-trilogy-10.hqx
    - https://github.com/benletchford/systemless/issues/8496
    license: Shareware
    rights_holder: Mindscope Software (Jesse C. Wood & Edward M. Wood)
    permission: >-
      Explicitly labeled shareware in the in-app Welcome and registration
      dialogs ($20 registration for the full version) and distributed publicly
      through the Info-Mac archive.
    notes: >-
      Original BinHex archive mindscopes-word-trilogy-10.hqx (4,007,000 bytes,
      SHA-256 e88704dfd64ca57c48b5a15f1428259550deec842e78be62295a787774a9f843)
      containing the Classic 68K Mindscope's Word Trilogy 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mindscopes-word-trilogy-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8496
    license: Shareware
    rights_holder: Mindscope Software (Jesse C. Wood & Edward M. Wood)
    permission: >-
      Captured from the unchanged mindscopes-word-trilogy-10.hqx archive running
      in Systemless.
---

![Mindscope's Word Trilogy 1.0 gameplay](incoming/mindscopes-word-trilogy-10/gameplay.png)

**Mindscope's Word Trilogy 1.0** is a 1999 classic 68k Macintosh shareware word
puzzle game by Jesse C. Wood and Edward M. Wood (Mindscope Software). It packs
three distinct letter-grid modes—*Scrolling Challenge*, *Under the Red*, and
*Red-Line-Fever*—where players chain adjacent tiles across a 5×8 board, target
2× bonus letters, and submit words before the red line catches up.
