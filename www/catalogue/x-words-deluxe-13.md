---
id: x-words-deluxe-13
kind: game
title: X-Words Deluxe 1.3
summary: >-
  Classic Macintosh crossword board game by Andrew Trevorrow and FreeVerse
  Software, featuring interactive computer opponents, customizable boards and
  scenarios, and multiple word lists.
developer: Andrew Trevorrow
publisher: FreeVerse Software
year: 1997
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
    systemless_version: cbf9bc79d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged X-Words Deluxe 1.3 BinHex
      archive on 68K (--prefer-classic-68k). Boots cleanly in 256-colour mode to
      the title screen, opens File -> New Game, enters player name Ben, deals
      tiles to the rack (Letters left: 78), drags W and E onto the centre 2 BY
      WORD square, and clicks DONE to score 8 points (Moves: 1, Letters left:
      76) across 800 frontend ticks (1,357 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8124
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/x-words-deluxe-13.hqx
    expected_sha256: 05976100d69163709646b2e7a56429776358f1597c717121f1c2da33d3432e99
    expected_size: 2741211
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/x-words-deluxe-13.hqx
    - https://github.com/benletchford/systemless/issues/8124
    license: Shareware
    rights_holder: FreeVerse Software & Andrew Trevorrow
    permission: >-
      Freely redistributable shareware submitted directly to the Info-Mac
      Archive by Colin Lynch (colin@freeverse.com, FreeVerse Software).
    notes: >-
      Original BinHex-encoded archive x-words-deluxe-13.hqx (2,741,211 bytes,
      SHA-256 05976100d69163709646b2e7a56429776358f1597c717121f1c2da33d3432e99)
      containing X-Words Deluxe 1.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/x-words-deluxe-13/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8124
    rights_holder: FreeVerse Software & Andrew Trevorrow
    permission: >-
      Fresh Systemless capture from the freely redistributable X-Words Deluxe
      1.3 distribution.
---

![X-Words Deluxe 1.3 gameplay](incoming/x-words-deluxe-13/gameplay.png)

**X-Words Deluxe 1.3** is a classic Macintosh crossword board game by Andrew
Trevorrow and FreeVerse Software (1997).

Play solo or against up to three interactive computer opponents across nine
skill levels, with multiple word lists (including Kids and Latin), customizable
boards and scenarios, and drag-and-drop letter tiles. Click the title screen,
choose **File -> New Game**, enter your name, drag letter tiles from the rack
onto the board, and click **DONE** to score your word.
