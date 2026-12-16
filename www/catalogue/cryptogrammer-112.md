---
id: cryptogrammer-112
kind: game
title: Cryptogrammer 1.1.2
summary: >-
  Classic Macintosh 68K cryptogram puzzle game by Lawrence V. Snyder where
  players decode encrypted quotes by substituting ciphertext letters using an interactive
  alphabet bar, substitution table, and letter-frequency chart.
developer: Lawrence V. Snyder
publisher: Lawrence V. Snyder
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
    systemless_version: 9ef67056c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cryptogrammer 1.1.2 BinHex
      archive on Classic 68K at 800x600. Launches cleanly with File, Edit, and Cryptogram
      menus; selecting ciphertext letters (D, R, C) and clicking replacement letters (T,
      H, E) on the bottom alphabet bar updates both the substitution table and the
      decoded puzzle text while removing used letters from the available-letters bar
      across 179 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7934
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
    sha256: 1a88f389266d33b2c64b740ac8e150a71df5b4b619a14dabde182d959fa735f6
    size_bytes: 103388
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cryptogrammer-112.hqx
    - https://github.com/benletchford/systemless/issues/7934
    license: Shareware
    rights_holder: Lawrence V. Snyder
    permission: >-
      Author-submitted Info-Mac shareware release by Larry Snyder
      (linksnyd@concentric.net).
    notes: >-
      Original BinHex-encoded Classic 68K Macintosh application Cryptogrammer v1.1.2
      by Lawrence V. Snyder (103,388 bytes, SHA-256
      1a88f389266d33b2c64b740ac8e150a71df5b4b619a14dabde182d959fa735f6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f929f931e5fadbc0fa3a9f30bce6cc5e2d21d02571691b95ce3f530fefc6d930
    size_bytes: 4440
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7934
    rights_holder: Lawrence V. Snyder
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Cryptogrammer 1.1.2 Macintosh Info-Mac distribution.
    notes: >-
      800-by-580 content-only Classic 68K gameplay capture showing an active
      cryptogram puzzle with ciphertext letters C, D, and R mapped to E, T, and H in the
      substitution table and decoded above the puzzle text, excluding the Classic Mac menu
      bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cryptogrammer-112.hqx
- https://github.com/benletchford/systemless/issues/7934
---

Cryptogrammer 1.1.2 is a 1995 Classic Macintosh cryptogram puzzle game by
Lawrence V. Snyder. Click any ciphertext letter in the left-hand table and pick
its plaintext replacement from the alphabet bar along the bottom to decode the
encrypted quote, or open the letter-frequency chart from the `Cryptogram` menu
to help crack tougher ciphers.

![Cryptogrammer 1.1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/f9/f929f931e5fadbc0fa3a9f30bce6cc5e2d21d02571691b95ce3f530fefc6d930.png)
