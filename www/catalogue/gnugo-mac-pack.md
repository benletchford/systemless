---
id: gnugo-mac-pack
kind: game
title: GnuGo Mac Pack 0.5
summary: >-
  Classic 68K Macintosh front-end (MacGnuGo 0.5) to the Free Software
  Foundation's GNU Go 2.6 engine, letting you play 19x19 Go (Baduk / WeiQi) against 10 AI
  strength levels or another human player.
developer: Free Software Foundation & MacGnuGo author
publisher: Info-Mac Archive
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 19cced34b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gnu-go-05.hqx archive on 68K
      (--prefer-classic-68k) at 800x600. Opens File -> New Game, selects Computer (GnuGo
      AI) for White and Human for Black, opens the 19x19 Go board, places two Black
      stones, and receives two immediate White AI responses across 605 frontend ticks
      (1,162 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8348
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
    sha256: 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af
    size_bytes: 1417743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    - https://github.com/benletchford/systemless/issues/8348
    license: GPL-2.0-or-later
    rights_holder: Free Software Foundation and MacGnuGo author (IceFlowr@concentric.net)
    permission: >-
      Author-submitted classic Macintosh freeware and free software (source code
      included) distributed via the Info-Mac Archive, wrapping the Free Software
      Foundation's GNU Go 2.6 engine.
    notes: >-
      Original BinHex-encoded archive gnu-go-05.hqx (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af) containing GnuGo Mac
      Pack 0.5 (MacGnuGo 0.5 and GnuGo_anymac).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9029edb8f9cffd9e90627aa6a1b1d6c2ddc4d2f36588813a82bb5bc764c395f7
    size_bytes: 1023
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8348
    license: GPL-2.0-or-later
    rights_holder: Free Software Foundation and MacGnuGo author (IceFlowr@concentric.net)
    permission: >-
      Fresh Systemless capture from the freely redistributable GnuGo Mac Pack 0.5
      Info-Mac free software distribution.
    notes: >-
      68K 403x421 content-only gameplay capture of MacGnuGo 0.5 after two turns
      against the GNU Go 2.6 AI engine.
---

![GnuGo Mac Pack 0.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/90/9029edb8f9cffd9e90627aa6a1b1d6c2ddc4d2f36588813a82bb5bc764c395f7.png)

**GnuGo Mac Pack 0.5** pairs a classic 68K Macintosh graphical interface
(**MacGnuGo 0.5**) with the Free Software Foundation's **GNU Go 2.6** engine.
It supports configurable board sizes, komi, handicap stones, 10 AI strength
levels, human-vs-AI or human-vs-human play, hints, and scoring.

Choose **File → New Game** to configure players and board settings, then click
intersections on the Go board to place stones.
