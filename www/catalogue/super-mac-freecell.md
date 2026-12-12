---
id: super-mac-freecell
kind: game
title: Super Mac Freecell 1.5
summary: >-
  Classic Macintosh FreeCell solitaire card game by David Bolen (BrBo Software)
  featuring unlimited undo, multi-column moves, and add-on card deck support.
developer: David Bolen
publisher: BrBo Software
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: df9d882ed
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Super Mac Freecell 1.5 .sit
      archive (Super Mac Freecell 1.5/Super Mac Freecell 1.5) on 68K at 800x600. Dismisses
      the shareware reminder dialog after countdown, deals a new game via File -> New
      Game (auto-playing Ace of Clubs to the foundation), moves 7 of Diamonds onto 8 of
      Clubs, and moves 3 of Diamonds to the first freecell (uncovering and
      auto-playing Ace of Spades to the second foundation) across 845 frontend ticks (1,417 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7390
runtime:
  executable_path: Super Mac Freecell 1.5/Super Mac Freecell 1.5
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: a6d39af1b406b14fde621bb7ffd59c8a6d02d6d7aebe504a27a4690135de914f
    size_bytes: 471745
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/s/
    - https://www.vintageapplemac.com/files/games/Super%20Mac%20Freecell%201.5.sit
    - https://github.com/benletchford/systemless/issues/7390
    rights_holder: David Bolen / BrBo Software
    permission: "Unchanged original Macintosh StuffIt archive of Super Mac Freecell 1.5 (September 28, 1997). The bundled Super Mac Freecell Readme states under License Agreement: \"The files Super Mac Freecell, Version 1.0 Card Face, Super Mac Freecell Readme, and Register constitute the Super Mac Freecell Package. You may freely copy and distribute the Super Mac Freecell, provided that: You do not sell any of the files in the Super Mac Freecell Package, and You do not alter any of the files in the Super Mac Freecell Package, and You always include all of the files in the Super Mac Freecell Package.\""
    notes: >-
      Original StuffIt archive containing Super Mac Freecell 1.5, Version 1.0 Card
      Face, Super Mac Freecell Readme, and Register (471,745 bytes, SHA-256
      a6d39af1b406b14fde621bb7ffd59c8a6d02d6d7aebe504a27a4690135de914f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5c6bf13bbf8a8c20dd74db7d1429796cf61de13eea94bc104fee7db600d89d0d
    size_bytes: 14252
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7390
    rights_holder: David Bolen / BrBo Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Super Mac Freecell 1.5
      Macintosh application.
    notes: >-
      613-by-416 content-only 68K gameplay capture showing the dealt FreeCell tableau
      after moving 7 of Diamonds onto 8 of Clubs and 3 of Diamonds to the first
      freecell with Ace of Clubs and Ace of Spades in the foundations, excluding window title
      bars, scrollbars, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/s/
- https://github.com/benletchford/systemless/issues/7390
---

![Super Mac Freecell 1.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/5c/5c6bf13bbf8a8c20dd74db7d1429796cf61de13eea94bc104fee7db600d89d0d.png)

Play **Super Mac Freecell 1.5** (1997), David Bolen's classic Macintosh shareware
implementation of FreeCell solitaire from BrBo Software. Move all fifty-two cards from
the eight playing columns to the four suit foundations using the four temporary
freecells, with support for unlimited undo, multi-column moves, and custom card decks.

## Controls

- **File → New Game** — Deal a new FreeCell layout
- **Click** a card to select it, then **click** a destination column, freecell, or foundation to move it
- **Option + Click** a buried card in a column to peek at it
- **Edit → Undo** — Undo previous moves
