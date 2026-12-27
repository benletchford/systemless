---
id: flipper-12
kind: game
title: Flipper 1.2
summary: >-
  Classic Macintosh 68K freeware Ataxx-style strategy board game by Joe Strout
  with resizable boards, optional random barriers, and two computer AI levels.
developer: Joe Strout
publisher: Joe Strout
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /flipper
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: e7005266b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Flipper 1.2 BinHex archive
      (Flipper.cpt/Flipper) on 68K. Opens the 7x7 color Flipper board and plays two human
      Blue cloning moves with immediate Red computer AI responses across 290 frontend
      ticks (890 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7707
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: ecd806f81
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Flipper 1.2 BinHex archive
      (Flipper.cpt/Flipper) on 68K. Launches directly to the 7x7 color board,
      selects and clones Blue discs, jumps across two squares, plays against the
      Red computer opponent, and flips adjacent pieces across 532 frontend ticks
      (1,132 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8741
runtime:
  executable_path: Flipper.cpt/Flipper
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a8f6e50df9cb3c06702fe823876d5e02e5aa5385f8c06d524eceb7a8c94fac36
    size_bytes: 96422
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flipper.hqx
    - https://github.com/benletchford/systemless/issues/7707
    - https://github.com/benletchford/systemless/issues/8741
    license: Freeware
    rights_holder: Joe Strout
    permission: Freeware submitted directly to the public Info-Mac archive on 30 Jan 1993 by the
      author Joe Strout (Miami University, Oxford OH).
    notes: Original BinHex-encoded Compact Pro archive containing the 68K Flipper 1.2 application
      (96,422 bytes, SHA-256 a8f6e50df9cb3c06702fe823876d5e02e5aa5385f8c06d524eceb7a8c94fac36).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d61c2126a9f25542c6629f13bebd3adeb3559c4bf64c5eb6e7ce34d0a2a3f326
    size_bytes: 1102
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7707
    rights_holder: Joe Strout
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Flipper 1.2
      Macintosh distribution.
    notes: >-
      246-by-246 content-only 68K gameplay capture showing Flipper 1.2 mid-game after
      two human Blue moves and two Red computer AI responses, excluding the Classic
      Mac menu bar, window title bar, and host UI.
- id: capture-flipper
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/flipper-12/flipper.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8741
    rights_holder: Joe Strout
    permission: Fresh Systemless capture from the freely redistributable freeware Flipper 1.2
      classic Macintosh application.
    notes: Content-only 236x236 gameplay capture of Flipper 1.2 on 68K showing the 7x7 color board
      mid-game with Blue and Red pieces after cloning, jumping, and flipping adjacent opponent
      discs, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/flipper.hqx
- https://github.com/benletchford/systemless/issues/7707
- https://github.com/benletchford/systemless/issues/8741
---

![Flipper 1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/d6/d61c2126a9f25542c6629f13bebd3adeb3559c4bf64c5eb6e7ce34d0a2a3f326.png)

Flipper 1.2 is a classic Macintosh 68K freeware Ataxx-style strategy board game
by Joe Strout. Players clone or jump colored pieces across a resizable grid to
flip adjacent opponent pieces, with optional random barriers and two levels of
computer opponent.
