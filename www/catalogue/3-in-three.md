---
id: 3-in-three
kind: game
title: 3 in Three
summary: >-
  Guide the number 3 through a surreal world of wordplay, logic, and visual
  puzzles in Cliff Johnson's follow-up to The Fool's Errand.
developer: Cliff Johnson
publisher: Inline Design
year: 1990
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Puzzle
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: d4f68b22d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cliff Johnson
      MAC-3-in-Three.zip archive on classic 68K at 512x384. Pressing Return dismisses the title screen
      into the animated Prologue; selecting For Letter or Worse from the - 1 - menu
      opens the wordplay puzzle, advances through the dialogue, and accepts typing 'r' to
      answer "So, what letter makes a taxi complain?" with the highlighted R replying "R
      makes a CAB CRAB!" with zero budget-exhausted frames across 1,190 frontend ticks
      (1,748 guest ticks). Browser qualification, sustained play, save-game
      persistence, and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7316
runtime:
  executable_path: 3 in Three/3 in Three
  screen_size:
  - 512
  - 384
artifacts:
- id: archive
  role: archive
  format: zip
  source:
    type: sha256
    sha256: c68bf04dea8149f6955d321240c02cf45549b3c7f9a7a87c722c1bc87f2c59ef
    size_bytes: 525625
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://web.archive.org/web/20120710133534/http://www.thefoolsgold.com/downloads/index.htm
    - >-
      https://web.archive.org/web/20120710133534/http://www.thefoolsgold.com/downloads/games-macintosh.htm
    - >-
      https://web.archive.org/web/20120626210700id_/http://www.thefoolsgold.com/downloads/MAC-3-in-Three.zip
    - https://github.com/benletchford/systemless/issues/7316
    rights_holder: Cliff Johnson
    permission: >-
      Cliff Johnson's archived site publicly offers his games without charge while
      asking players to respect their copyrights and trademarks. This is the unchanged
      Macintosh ZIP linked from his own download page; no claim of an open-source licence
      or broader rights is made.
    notes: >-
      Original ZipIt Macintosh package containing the 3 in Three application and its
      3 puzzles data file. The preserved ZIP is 525,625 bytes with SHA-256
      c68bf04dea8149f6955d321240c02cf45549b3c7f9a7a87c722c1bc87f2c59ef.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8b42ca0b02b02e6b1b3e78baa33aaf75c86d7645b83b605b27afc195cfd02146
    size_bytes: 22294
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7316
    rights_holder: Cliff Johnson
    permission: >-
      Fresh Systemless capture from the copyright holder's freely distributed
      Macintosh game. The game artwork remains Cliff Johnson's copyright.
    notes: >-
      512-by-322 content-only crop of the deterministic classic 68K guest framebuffer
      captured during active For Letter or Worse gameplay after answering a riddle,
      excluding the Classic Mac menu bar, border, and host UI.
references:
- >-
  https://web.archive.org/web/20120710133534/http://www.thefoolsgold.com/downloads/games-macintosh.htm
- https://github.com/benletchford/systemless/issues/7316
---

![3 in Three gameplay](https://assets.systemless.org/catalogue/media/sha256/8b/8b42ca0b02b02e6b1b3e78baa33aaf75c86d7645b83b605b27afc195cfd02146.png)

Guide a displaced numeral **3** back home through a whimsical computer world of
wordplay, logic grids, and visual riddles in **3 in Three** (1990), Cliff
Johnson's acclaimed puzzle adventure and follow-up to *The Fool's Errand*.

## Controls

- **Return / Click** — Dismiss the title screen and advance story dialogue
- **Menus (`- 1 -` through `- 5 -`)** — Jump between unlocked chapters and puzzles
- **Keyboard & Mouse** — Type letters or click puzzle elements to solve each riddle
