---
id: guessword-15
kind: game
title: Guessword 1.5
summary: >-
  Classic Macintosh 68K Mastermind-style word-guessing game by Miguel Frias
  (MigoSoftWare) supporting both two-player custom words and solo built-in example words.
developer: Miguel Frias
publisher: Info-Mac
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 3fc3f55d6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Guessword 1.5 BinHex archive on
      Classic 68K at 800x600. Boots cleanly through the personalization dialog and
      timed MigoSoftWare splash screen to the Guessword window, starts a round via Word
      menu and Example target word (7 letters), accepts a typed guess ("blankes") in the
      Your try dialog, and records Try 1 with 6 correct letters across 427 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7907
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 298e36a60d6c30aed364f5289fb4d390d597adc933b42e2069b2b16bdb07861a
    size_bytes: 27240
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/guessword-15.hqx
    - https://github.com/benletchford/systemless/issues/7907
    license: Freeware
    rights_holder: Miguel Frias
    permission: >-
      Directly submitted by the author (Miguel Frias) to the public Info-Mac archive
      on 26 April 1995 for public distribution.
    notes: >-
      Original BinHex-encoded archive of Guessword 1.5 (27,240 bytes, SHA-256
      298e36a60d6c30aed364f5289fb4d390d597adc933b42e2069b2b16bdb07861a).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 76d782082c05db199278dd6a44f9d72bc96533d229791262081abc9fd78f2e3f
    size_bytes: 1193
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7907
    rights_holder: Miguel Frias
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Guessword 1.5
      distribution.
    notes: >-
      230-by-299 content-only Classic 68K gameplay capture showing an active
      Guessword 1.5 round with the first scored guess ("blankes", Try 1, Correct 6) and the
      7-letter target status bar, with no Classic Mac menu bar, window title bar, or
      desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/guessword-15.hqx
- https://github.com/benletchford/systemless/issues/7907
---

Guessword 1.5 is a 1995 classic Macintosh 68K Mastermind-style word deduction
game by Miguel Frias (MigoSoftWare). Enter a secret word of 2 to 10 letters for
another player—or click **Example** for a solo round—and narrow down the target
word from the count of matching letters after each guess.

![Guessword 1.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/76/76d782082c05db199278dd6a44f9d72bc96533d229791262081abc9fd78f2e3f.png)
