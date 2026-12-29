---
id: crafty-chess
kind: game
title: Crafty Chess 9.30
summary: >-
  Classic Macintosh port of Robert M. Hyatt's renowned Crafty chess engine with
  an opening book, algebraic move entry, pondering, and ASCII board display.
developer: Robert M. Hyatt and Lloyd Lim
publisher: Lim Unlimited
year: 1996
architectures:
- 68k
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 6a8d1950e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Crafty Chess (FAT).sit archive
      (Crafty Chess (FAT)/Crafty (fat)) on PowerPC at 16-bit depth (800x600). Boots to
      the Crafty 9.30 console window, accepts ponder off and 1. e4, replies 1... e5
      from the bundled book.bin opening book, and renders the board on d, with zero
      budget-exhausted frames across 394 frontend ticks (394 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7367
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 6a8d1950e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Crafty Chess (FAT).sit archive
      (Crafty Chess (FAT)/Crafty (fat)) on classic 68K at 8-bit depth (800x600). Boots
      to the Crafty 9.30 console window, accepts 1. e4, replies 1... c5 from the
      bundled book.bin opening book, and begins pondering, with zero budget-exhausted frames
      across 502 frontend ticks (1,102 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7367
runtime:
  executable_path: Crafty Chess (FAT)/Crafty (fat)
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 8a6569815bf97e97b5bcc514a5055680b96debca2e2bcf3f4809a335c26ea7ca
    size_bytes: 885473
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/Crafty%20Chess%20%28FAT%29.sit
    - https://github.com/benletchford/systemless/issues/7367
    rights_holder: Robert M. Hyatt and Lloyd Lim
    permission: "Unchanged original Macintosh StuffIt archive of Crafty Chess 9.30 (FAT). The bundled Read Me states: \"Crafty, copyrighted 1996 by Robert M. Hyatt, Ph.D., Associate Professor of Computer and Information Sciences, University of Alabama at Birmingham. All rights reserved. No part of this program may be reproduced in any form or by any means, for any commercial (for profit/sale) reasons. This program may be freely distributed, used, and modified, so long as such use does not in any way result in the sale of all or any part of the source, the executables, or other distributed materials that are a part of this package.\" and \"The Macintosh port of Crafty is by Lloyd Lim <Lloyd_Lim@limunltd.com>. The Macintosh versions may not be redistributed without this Read Me file.\""
    notes: >-
      Original StuffIt archive containing Crafty (fat) (fat 68K/PPC application),
      book.bin, books.bin, Crafty Help output, crafty.faq, and Read Me (885,473 bytes,
      SHA-256 8a6569815bf97e97b5bcc514a5055680b96debca2e2bcf3f4809a335c26ea7ca).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1e43dd082354a93a4e918d9330ef164c2a9d989bac1af1c672b17aaf09a18111
    size_bytes: 2602
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7367
    rights_holder: Robert M. Hyatt and Lloyd Lim
    permission: >-
      Fresh Systemless capture from the freely redistributable Crafty Chess 9.30
      Macintosh application.
    notes: >-
      Cropped 428-by-293 content-only PowerPC guest window showing Crafty v9.30 after
      playing 1. e4 e5 from its opening book and displaying the board, excluding the
      Classic Mac menu bar and host UI.
references:
- https://www.vintageapplemac.com/software/games/c/
- https://github.com/benletchford/systemless/issues/7367
---

![Crafty Chess 9.30 gameplay](https://assets.systemless.org/catalogue/media/sha256/1e/1e43dd082354a93a4e918d9330ef164c2a9d989bac1af1c672b17aaf09a18111.png)

Challenge **Crafty Chess 9.30** (1996), Lloyd Lim's classic Macintosh port of
Robert M. Hyatt's renowned Crafty chess engine. Includes a bundled opening book,
full algebraic move notation, background pondering, and configurable time
controls in a classic Macintosh console window.

## Controls

- **Algebraic notation (e.g. `e4`, `Nf3`, `O-O`)** — Enter your move at the `White(n):` prompt and press Return
- **`d`** — Display the current chess board
- **`help`** — List available engine commands
- **`ponder off` / `ponder on`** — Toggle thinking on the opponent's time
- **`new` / `quit`** — Start a new game or exit Crafty
