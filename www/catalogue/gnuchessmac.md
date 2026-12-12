---
id: gnuchessmac
kind: game
title: GnuChessMac 4.0
summary: >-
  Classic Macintosh port of GNU Chess 4.0 with an opening book, PGN game saving,
  algebraic move list, and Human vs Mac, Mac vs Mac, or two-player modes.
developer: Dan Oetting, Rolf Exner, and GNU Chess contributors
publisher: Free Software Foundation / Dan Oetting
year: 1996
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Strategy
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 24f7c5740
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GnuChessMac 4.0.sit archive
      (GnuChessMac 4.0/GnuChessMac 4.0) on classic 68K at 8-bit depth (800x600). Launches
      cleanly to the Information, Game List, and Gnu Chess board windows, selects
      Players -> Human vs Mac, accepts dragging White's e2 pawn to e4, and receives the
      engine's opening-book reply 1... e5 with algebraic notation recorded in the Game List
      and active clock countdown (15:00 to 14:57), with zero budget-exhausted frames
      across 342 frontend ticks (914 guest ticks). PowerPC slice halts on unsupported
      CFM import InterfaceLib:AESuspendTheCurrentEvent and is not enabled. Browser
      qualification remains unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7356
runtime:
  executable_path: GnuChessMac 4.0/GnuChessMac 4.0
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 9ff2860d8952c13088b312a1697ff5cbfdbff716c793ae573ee0b0f691677633
    size_bytes: 171157
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/g/
    - https://www.vintageapplemac.com/files/games/GnuChessMac%204.0.sit
    - https://github.com/benletchford/systemless/issues/7356
    rights_holder: Free Software Foundation, Dan Oetting, and Rolf Exner
    permission: "Unchanged original Macintosh StuffIt archive of GnuChessMac 4.0 distributed under the GNU General Public License Version 2 (full COPYING bundled in the archive). The bundled README states: \"GnuChessMac 4.0 is a free chess game for the Macintosh derived from GNU Chess 4.0 available on other platforms. It is distributed under a GNU Public License and may be given away, but not sold. See the file 'Copying' for details of the GNU Public LIcense.\""
    notes: >-
      Original StuffIt archive containing GnuChessMac 4.0 (fat 68K/PPC application),
      README, COPYING (GPL v2), openings.big, and openings.pgn (171,157 bytes, SHA-256
      9ff2860d8952c13088b312a1697ff5cbfdbff716c793ae573ee0b0f691677633).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f19c279fed662f04025f62c4c3d03023044344f6839bef5ee300e881960953cc
    size_bytes: 3327
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7356
    rights_holder: Free Software Foundation, Dan Oetting, and Rolf Exner
    permission: >-
      Fresh Systemless capture from the GPL-licensed GnuChessMac 4.0 Macintosh
      application.
    notes: >-
      Cropped 442-by-322 content-only 68K guest playfield showing the Information,
      Game List, and Gnu Chess board windows after playing 1. e4 e5 in Human vs Mac mode,
      excluding the Classic Mac menu bar and host UI.
references:
- https://www.vintageapplemac.com/software/games/g/
- https://github.com/benletchford/systemless/issues/7356
---

![GnuChessMac 4.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/f1/f19c279fed662f04025f62c4c3d03023044344f6839bef5ee300e881960953cc.png)

Play classic Macintosh chess with **GnuChessMac 4.0** (1996), Dan Oetting and
Rolf Exner's Macintosh port of GNU Chess 4.0. Features a full opening book,
standard algebraic notation move list, chess clocks, PGN game saving and
loading, and configurable difficulty levels.

GnuChessMac starts in **Human vs Human** mode so you can set up any opening;
choose **Players -> Human vs Mac** (Command-1) to play White against the
computer, or **Players -> Mac vs Human** (Command-2) to play Black.

## Controls

- **Drag and drop** — Move pieces across the board (move the King two squares to castle)
- **Command-1 / Command-2 / Command-3 / Command-4** — Switch between Human vs Mac, Mac vs Human, Mac vs Mac, and Human vs Human
- **File -> New Game / Open / Save** — Reset the board or save and load games in PGN format
