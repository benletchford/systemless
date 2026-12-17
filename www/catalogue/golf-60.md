---
id: golf-60
kind: game
title: Golf 6.0
summary: >-
  Classic 1994 Macintosh Golf solitaire card game by Michael A. Casteel with
  color playing cards, drag-and-drop card play, multi-player score tracking, and replay
  support.
developer: Michael A. Casteel
publisher: Michael A. Casteel
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: fd2ac5d96
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged golf-60.hqx archive on classic
      68K (--prefer-classic-68k) at 512x384. Dismisses the About Golf dialog, clicks
      Play in the Scores dialog, completes the 35-card tableau deal, flips three stock
      cards (stock 17 to 14) to reveal the Jack of Diamonds, and drags a three-card chain
      (10 of Hearts, Jack of Spades, 10 of Diamonds) onto the foundation (tableau 35
      to 32) across 808 frontend ticks (1,408 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8173
runtime:
  executable_path: Golf6.0 Folder/Golf 6.0
  screen_size:
  - 512
  - 384
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 13a9ab185ba59bace2f831e786983aa8655a9faefffff962e62e9ae2fd8bc1b7
    size_bytes: 65089
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/golf-60.hqx
    - https://github.com/benletchford/systemless/issues/8173
    license: Shareware
    rights_holder: Michael A. Casteel
    permission: >-
      Author-submitted shareware uploaded by Michael A. Casteel (mac@unison.com) to
      the Info-Mac Archive; the in-app About dialog explicitly grants permission to
      freely copy and distribute the program.
    notes: >-
      Original BinHex-encoded Compact Pro archive golf-60.hqx (65,089 bytes, SHA-256
      13a9ab185ba59bace2f831e786983aa8655a9faefffff962e62e9ae2fd8bc1b7) containing Golf
      6.0 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8addcff82c89c997d647f1495bd4be7f58aa4065324bd5b97e07db5f49a22879
    size_bytes: 21737
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8173
    rights_holder: Michael A. Casteel
    permission: >-
      Fresh Systemless capture from the freely redistributable Golf 6.0 Info-Mac
      shareware distribution.
    notes: >-
      512-by-384 content-only Classic 68K gameplay capture showing Golf 6.0 mid-hand
      with 32 cards remaining on the seven-column tableau, 14 cards in the stock, and a
      three-card chain played onto the foundation.
---

![Golf 6.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/8a/8addcff82c89c997d647f1495bd4be7f58aa4065324bd5b97e07db5f49a22879.png)

**Golf 6.0** is a 1994 Classic Macintosh solitaire card game by Michael A. Casteel,
continuing one of the original 1984 Macintosh shareware games with full color cards,
multi-player score tracking, and game replay.

Click the stock pile to turn up a foundation card, then drag exposed tableau cards
one rank higher or lower onto the foundation to clear as many of the 35 tableau cards
as possible.
