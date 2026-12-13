---
id: five-stones-24
kind: game
title: FiveStones 2.4
summary: >-
  Classic Macintosh fat-binary (PowerPC and 68K) Go-Moku / Connect-Five board
  game by Xin Xu featuring multiple difficulty levels on a 19x19 wooden grid.
developer: Xin Xu
publisher: Xin Xu
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 5d50f6fb1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged FiveStones 2.4 BinHex archive
      (FiveStones2.4 ƒ/FiveStones2.4) on PowerPC at 800x600. Dismisses the shareware
      splash dialog, starts a new game via Game -> New Game, places black stones on the
      19x19 Go-Moku board, and receives AI white-stone counter-moves across 440 frontend
      ticks (390 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7577
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 5d50f6fb1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged FiveStones 2.4 BinHex archive
      (FiveStones2.4 ƒ/FiveStones2.4) on classic 68K at 800x600. Dismisses the shareware
      splash dialog, starts a new game via Game -> New Game, places black stones on
      the 19x19 Go-Moku board, and receives AI white-stone counter-moves across 440
      frontend ticks (987 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7577
runtime:
  executable_path: FiveStones2.4 ƒ/FiveStones2.4
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b
    size_bytes: 109973
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
    - https://github.com/benletchford/systemless/issues/7577
    license: Shareware
    rights_holder: Xin Xu
    permission: >-
      Author-submitted $10 shareware explicitly uploaded by Xin Xu
      (xux@ucunix.san.uc.EDU) on 1995-02-03 to the Info-Mac archive for public redistribution on both 68K
      and PowerMac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing FiveStones 2.4 fat binary
      (109,973 bytes, SHA-256
      9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 51d21fd25d32767c6fa04bf7f4707f9d74f4c521afbc592f905114612e4f4f73
    size_bytes: 778
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7577
    rights_holder: Xin Xu
    permission: >-
      Fresh Systemless capture from the freely redistributable FiveStones 2.4
      Macintosh shareware application.
    notes: >-
      400-by-400 content-only PowerPC gameplay capture showing a 19x19 Go-Moku match
      in progress with black player stones and white AI stones (triangle marking the
      latest AI move), excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
- https://github.com/benletchford/systemless/issues/7577
---

Play **FiveStones 2.4** (1995), **Xin Xu's** classic Macintosh fat-binary
(PowerPC and 68K) Go-Moku / Connect-Five strategy game. Take turns placing
black and white stones on a 19×19 wooden grid, aiming to be the first to align
five stones in a row horizontally, vertically, or diagonally.

## Getting Started

- Click **Not Yet** on the startup shareware notice, then choose **Game → New
  Game** to open a fresh match.
- Click any empty intersection on the board to place your black stone; the
  computer responds with a white stone marked with a small triangle.
- Use the **Level** menu to adjust AI difficulty, or **Game → Start Over**
  (`⌘G`) to reset the current board.
