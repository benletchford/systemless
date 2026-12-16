---
id: burning-monkey-solitaire
kind: game
title: Burning Monkey Solitaire
summary: >-
  Classic Macintosh comedy solitaire collection by FreeVerse Software set in a
  packed monkey theater with custom monkey face cards and lively audience antics.
developer: FreeVerse Software
publisher: FreeVerse Software
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 190f18d77
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Burning Monkey Solitaire.sit
      archive (Burning Monkey Solitaire/Monkey Solitaire (large) ƒ/Burnin Monkey
      Solitaire) on classic 68K at 800x600. Dismisses the shareware registration dialog via
      Don't Register, deals 3 cards from the stock pile onto the waste pile, and drags the
      6 of Hearts onto the 7 of Clubs, flipping the face-down card beneath it (9 of
      Diamonds) across 380 frontend ticks (980 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7949
runtime:
  executable_path: Burning Monkey Solitaire/Monkey Solitaire (large) ƒ/Burnin Monkey Solitaire
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 2e3b676738ee5ebde7b3714d087e5a181e0b1613219308cf262993aa1513f103
    size_bytes: 4496816
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/b/
    - https://www.vintageapplemac.com/files/games/Burning%20Monkey%20Solitaire.sit
    - https://github.com/benletchford/systemless/issues/7949
    license: Shareware
    rights_holder: FreeVerse Software
    permission: >-
      Unchanged original Macintosh StuffIt shareware archive of Burning Monkey
      Solitaire distributed by FreeVerse Software for free shareware trial and redistribution.
    notes: >-
      Original StuffIt archive containing Burning Monkey Solitaire in large and small
      screen editions (4,496,816 bytes, SHA-256
      2e3b676738ee5ebde7b3714d087e5a181e0b1613219308cf262993aa1513f103).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f4715adac4c88e6e3e8fb7bc9d3ed96b6c5d577867d8a165674f7fd227ab574b
    size_bytes: 114346
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7949
    rights_holder: FreeVerse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Burning Monkey
      Solitaire Macintosh shareware distribution.
    notes: >-
      800-by-564 content-only Classic 68K gameplay capture showing Klondike solitaire
      in the monkey theater after dealing from the stock pile and moving the 6 of
      Hearts onto the 7 of Clubs, excluding the Classic Mac menu bar and window title bar.
references:
- https://www.vintageapplemac.com/software/games/b/
- https://www.vintageapplemac.com/files/games/Burning%20Monkey%20Solitaire.sit
- https://github.com/benletchford/systemless/issues/7949
---

Burning Monkey Solitaire is a 1996 Classic Macintosh shareware solitaire game by
FreeVerse Software set inside a lively monkey theater complete with balcony
hecklers, custom monkey face cards, and multiple solitaire variants.

![Burning Monkey Solitaire Klondike gameplay](https://assets.systemless.org/catalogue/media/sha256/f4/f4715adac4c88e6e3e8fb7bc9d3ed96b6c5d577867d8a165674f7fd227ab574b.png)

Dismiss the shareware registration dialog with **Don't Register**, then click
the stock pile to deal cards and drag cards across the tableau to play.
