---
id: gnu-shogi-11e
kind: game
title: GNU Shogi 1.1E
summary: >-
  Classic Macintosh 68K port of GNU Shogi (Japanese chess) by Matthias Mutz and
  Kazuhiko Seki. Play full 9x9 Shogi against the computer with piece drops,
  promotions, opening book, and game clocks.
developer: Matthias Mutz and Kazuhiko Seki
publisher: Info-Mac
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8cdd26d62
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GNU Shogi 1.1E BinHex archive
      (gnu-shogi-11e.hqx) on Classic 68K (GNU Shogi 1.1E/GNU SHOGI 1.1E). Dismisses the
      GPL splash screen, opens the 9x9 Shogi board (New Game), drags Black's pawn from
      7g to 7f, and receives the AI reply 8c -> 8d P with move counter 3 MV and updated
      clocks across 405 frontend ticks (1,005 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7615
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
    sha256: c455f3cca8957b9a53c03d3b2861f48d25f9a3045c828c50a7946540afc601e2
    size_bytes: 331193
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-shogi-11e.hqx
    - https://github.com/benletchford/systemless/issues/7615
    license: GPL
    rights_holder: Matthias Mutz, Kazuhiko Seki, and Free Software Foundation
    permission: >-
      Free software distributed under the GNU General Public License (GPL), as stated
      on the in-app splash screen, and submitted to the Info-Mac archive
      (/info-mac/game/brd/gnu-shogi-11e.hqx, January 1994) for public redistribution.
    notes: >-
      Original BinHex-encoded self-extracting archive containing GNU Shogi 1.1E for
      Classic 68K Macintosh (331,193 bytes, SHA-256
      c455f3cca8957b9a53c03d3b2861f48d25f9a3045c828c50a7946540afc601e2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 444de464f6516011faa022786d066b1fd4498da5de03cf370b30504370ed6a27
    size_bytes: 4766
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7615
    rights_holder: Matthias Mutz, Kazuhiko Seki, and Free Software Foundation
    permission: >-
      Fresh Systemless capture from the freely redistributable GPL GNU Shogi 1.1E
      Macintosh distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing GNU Shogi 1.1E
      mid-game after Black 7g -> 7f and White's AI reply 8c -> 8d P (3 MV), excluding the
      Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-shogi-11e.hqx
- https://github.com/benletchford/systemless/issues/7615
---

![GNU Shogi 1.1E gameplay](https://assets.systemless.org/catalogue/media/sha256/44/444de464f6516011faa022786d066b1fd4498da5de03cf370b30504370ed6a27.png)

Play **GNU Shogi 1.1E** (1994) by Matthias Mutz and Kazuhiko Seki, a classic
Macintosh 68K port of Japanese chess (Shogi) based on GNU Shogi 1.1p02. Unlike
Western chess, captured pieces can be dropped back onto the 9×9 board on your
turn and most pieces promote when entering the opponent's camp.

## Getting Started

- Click anywhere on the opening GPL splash screen to open the 9×9 Shogi board.
- Drag any Black piece (such as the pawn at **7g → 7f**) to make your opening
  move; the computer plays White and displays its reply in the right-hand move
  panel.
- Use the **Game** and **Option** menus to start a new game, adjust difficulty,
  or toggle display and sound preferences.
