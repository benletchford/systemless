---
id: genius-14
kind: game
title: Genius 1.4
summary: >-
  Classic Macintosh triangular peg solitaire game by Jeremy Vineyard (Viperware),
  where players jump pegs over adjacent pegs on a 15-hole wooden board to leave
  only a single peg remaining.
developer: Jeremy Vineyard
publisher: Viperware
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: cbb4a5436
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Genius 1.4 BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots cleanly to the Viperware shareware
      dialog, dismisses it to the 15-hole triangular wooden peg board (14 pegs, center hole
      empty), and completes two consecutive peg-jump drags ((5,2) over (4,2) into (3,2),
      then (5,4) over (5,3) into (5,2)) reducing the board to 12 pegs across 335
      frontend ticks (935 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8104
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8c5cb4bb1e16ea25b64877f17d571025e66e1b5ddaf861c7d8cf94fe10d25f6c
    size_bytes: 275819
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/genius-14.hqx
    - https://github.com/benletchford/systemless/issues/8104
    license: Shareware
    rights_holder: Jeremy Vineyard (Viperware)
    permission: >-
      Freely redistributable shareware (15-day evaluation) submitted directly to the
      Info-Mac Archive by author Jeremy Vineyard (jeremyv@viperware.com).
    notes: >-
      Original BinHex-encoded StuffIt archive (275,819 bytes, SHA-256
      8c5cb4bb1e16ea25b64877f17d571025e66e1b5ddaf861c7d8cf94fe10d25f6c) containing the Classic 68K
      application Genius 1.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8d543b67044134bcc150ff96d2c1907744188523c1b37376dbe7d0f90ee5b6c4
    size_bytes: 31799
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8104
    rights_holder: Jeremy Vineyard (Viperware)
    permission: >-
      Fresh Systemless capture from the freely redistributable Genius 1.4
      distribution.
---

![Genius 1.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/8d/8d543b67044134bcc150ff96d2c1907744188523c1b37376dbe7d0f90ee5b6c4.png)

**Genius 1.4** is a classic Macintosh rendition of the triangular peg solitaire
puzzle by Jeremy Vineyard (Viperware).

The object of the game is to remove all pegs from the 15-hole triangular wooden
board except one by jumping over adjacent pegs. Click any peg and drag it to an
open destination hole two spaces away to jump and remove the peg in between.
