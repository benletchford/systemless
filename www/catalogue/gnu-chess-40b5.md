---
id: gnu-chess-40b5
kind: game
title: GNU Chess 4.0b5
summary: >-
  Classic Macintosh fat-binary port of the GNU Chess 4.0 engine by Dan Oetting,
  Tom Gerardy, and Airy Andre (1995), featuring an opening book, chess clocks,
  move-list tracking, and Human vs Mac, Mac vs Human, Mac vs Mac, and Human vs Human
  modes.
developer: Dan Oetting, Tom Gerardy, and Airy Andre
publisher: Free Software Foundation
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
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: d35febc87
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged GNU Chess 4.0b5 BinHex archive
      on PowerPC (--prefer-powerpc). Boots cleanly to the Gnu Chess board, Information,
      and Game List windows, loads openings.pgn, drags the white e2 pawn to e4,
      updates the clock from 15:00 to 14:58, receives the engine's e7e5 reply, and logs "1.
      e2e4  e7e5" in the Game List across 260 frontend ticks (260 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8137
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: d35febc87
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GNU Chess 4.0b5 BinHex archive
      on 68K (--prefer-classic-68k). Boots cleanly to the Gnu Chess board, Information,
      and Game List windows, loads openings.pgn, drags the white e2 pawn to e4,
      updates the clock from 15:00 to 14:58, receives the engine's e7e5 reply, and logs "1.
      e2e4  e7e5" in the Game List across 260 frontend ticks (860 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8137
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: b5094a382c19ee26c406769b0e6d6202cc16837d0af9518cffc94e858249fd97
    size_bytes: 232645
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-chess-40b5.hqx
    - https://github.com/benletchford/systemless/issues/8137
    license: GPL
    rights_holder: Free Software Foundation
    permission: >-
      Free software distributed under the GNU General Public License (GPL) via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive gnu-chess-40b5.hqx (232,645 bytes, SHA-256
      b5094a382c19ee26c406769b0e6d6202cc16837d0af9518cffc94e858249fd97) containing the
      fat-binary GnuChessMac40b5 application and openings.pgn.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 6f337c5d50953c687b11188a5bd51fe77adceca9332799c4fd0865cfb857de8d
    size_bytes: 3465
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8137
    rights_holder: Free Software Foundation
    permission: >-
      Fresh Systemless capture from the freely redistributable GNU Chess 4.0b5 GPL
      distribution.
---

![GNU Chess 4.0b5 gameplay](https://assets.systemless.org/catalogue/media/sha256/6f/6f337c5d50953c687b11188a5bd51fe77adceca9332799c4fd0865cfb857de8d.png)

**GNU Chess 4.0b5** is a classic Macintosh fat-binary (PowerPC and 68K) port of
the GNU Chess 4.0 engine by Dan Oetting, Tom Gerardy, and Airy Andre (1995).

Drag any piece to a legal destination square to make a move. The Information
window tracks both players' clocks while the Game List window records the full
move history, and the Players menu lets you switch between Human vs Mac, Mac vs
Human, Mac vs Mac, and Human vs Human play.
