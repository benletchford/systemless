---
id: cryptix-111
kind: game
title: Cryptix 1.1.1
summary: >-
  Classic Macintosh 68K crypto-quote word puzzle game by Kevin Hayes, where
  players decipher encrypted newspaper-style quotations by substituting letters with an
  on-screen alphabet palette.
developer: Kevin Hayes
publisher: Info-Mac
year: 1997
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
    systemless_version: 7a35b4070
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cryptix 1.1.1 BinHex archive on
      Classic 68K at 800x600. Boots cleanly to the Cryptix Game window with the
      encrypted quote and A-Z letter palette, accepts clicking ciphertext letters and typing
      replacements (T, H, M, O), and updates all matching occurrences across 368
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7916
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
    sha256: db261d8a2bdd3982ca8500b5b0b5c4f9c05652f1c902a8b11f8a75787a87d941
    size_bytes: 584802
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cryptix-111.hqx
    - https://github.com/benletchford/systemless/issues/7916
    license: Shareware
    rights_holder: Kevin Hayes
    permission: "Explicitly granted by the author (Kevin Hayes, hayesk@is.dal.ca) in the Info-Mac submission header: \"Please feel free to upload Cryptix to other BBS's, FTP archives, or on CD-ROMs.\""
    notes: >-
      Original BinHex-encoded archive of Cryptix 1.1.1 (584,802 bytes, SHA-256
      db261d8a2bdd3982ca8500b5b0b5c4f9c05652f1c902a8b11f8a75787a87d941).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1feeaa8797bae36fd8a12faba173cf8bd29e25823f703cbe57c9c4e2b278a8d0
    size_bytes: 31390
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7916
    rights_holder: Kevin Hayes
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Cryptix 1.1.1
      distribution.
    notes: >-
      513-by-343 content-only Classic 68K gameplay capture showing an active Cryptix
      1.1.1 puzzle with live letter substitutions and the A-Z palette, with no Classic
      Mac menu bar, window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/cryptix-111.hqx
- https://github.com/benletchford/systemless/issues/7916
---

Cryptix 1.1.1 is a 1997 classic Macintosh crypto-quote puzzle game by Kevin
Hayes. Click any encrypted letter in the quotation and type its plaintext
replacement to decipher the phrase, with live substitution across every
matching letter in the puzzle.

![Cryptix 1.1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/1f/1feeaa8797bae36fd8a12faba173cf8bd29e25823f703cbe57c9c4e2b278a8d0.png)
