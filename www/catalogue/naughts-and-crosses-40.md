---
id: naughts-and-crosses-40
kind: game
title: Naughts & Crosses 4.0
summary: >-
  Classic 1998 Macintosh 68K tic-tac-toe board game by Marc Boxall supporting
  two-player, human-versus-computer, and zero-player computer-versus-computer
  modes.
developer: Marc Boxall
publisher: Marc Boxall
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: fdc5c7a0d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged naughts-crosses.hqx
      archive on Classic 68K (--prefer-classic-68k) at 800x600. Boots
      Naughts & Crosses 4.0, renders the 3x3 board, and completes alternating
      X and O moves across 255 frontend ticks (840 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8222
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/naughts-crosses.hqx
    expected_sha256: f46220af3c87e71e0a93870925783f5b5f6a4ae41f33cba982a1f1637b263715
    expected_size: 23245
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/naughts-crosses.hqx
    - https://github.com/benletchford/systemless/issues/8222
    license: Freeware
    rights_holder: Marc Boxall
    permission: >-
      Freeware uploaded by Marc Boxall (mboxall@whitley.unimelb.edu.au) to the
      Info-Mac Archive on 13 March 1998. The in-app About dialog explicitly
      states: "This game is freeware. You may distribute it, but not for
      profit."
    notes: >-
      Original BinHex-encoded archive naughts-crosses.hqx (23,245 bytes,
      SHA-256 f46220af3c87e71e0a93870925783f5b5f6a4ae41f33cba982a1f1637b263715)
      containing the 68K Naughts & Crosses 4.0 application (Marc N&C).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/naughts-and-crosses-40/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8222
    license: Freeware
    rights_holder: Marc Boxall
    permission: >-
      Gameplay screenshot captured directly from Naughts & Crosses 4.0 running
      in Systemless and cropped to the game window content surface.
---

![Naughts & Crosses 4.0 gameplay](incoming/naughts-and-crosses-40/gameplay.png)

**Naughts & Crosses 4.0** is a classic 1998 Macintosh 68K tic-tac-toe game by
Marc Boxall. It features a clean System 7 textured 3×3 board and supports
playing against a friend, against the computer, or watching the computer play
against itself in zero-player mode.

Click any open square to place an **X** or **O** on your turn. Use the **File**
menu to start a new game or switch player modes.
