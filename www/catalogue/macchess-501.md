---
id: macchess-501
kind: game
title: MacChess 5.0.1
summary: >-
  1998 classic Macintosh PowerPC freeware master-strength chess program by Wim
  van Beusekom with a 66,000-move opening book, ECO display, and analysis windows.
developer: Wim van Beusekom
publisher: Wim van Beusekom
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 1cc5417b4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mac-chess-501.hqx archive
      on PowerPC (MacChess 5.0.1 EN/MacChess 5.0.1). Verifies clean startup with
      the 66,022-move opening book, dragging White moves 1. e4 and 2. Nf3,
      MacChess AI replies 1... e5 and 2... Nc6, ECO opening book updates (B00 /
      C20 King's Pawn Game), move list notation, and live turn clocks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8563
runtime:
  executable_path: MacChess 5.0.1 EN/MacChess 5.0.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/mac-chess-501.hqx
    expected_sha256: 106c8c1418ced6e138b9de1c6a158acd4c4e7cc877156f627cab64e875ca6ad9
    expected_size: 536893
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/mac-chess-501.hqx
    - https://github.com/benletchford/systemless/issues/8563
    license: Freeware (non-commercial redistribution permitted)
    rights_holder: Wim van Beusekom
    permission: >-
      Submitted to Info-Mac on 27 August 2000 by Richard A. Fowell as a free
      master-strength chess program; copyright notice by Wim van Beusekom (1998)
      restricts only for-profit and CD-ROM distribution without permission.
    notes: >-
      Original BinHex archive mac-chess-501.hqx (536,893 bytes, SHA-256
      106c8c1418ced6e138b9de1c6a158acd4c4e7cc877156f627cab64e875ca6ad9).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macchess-501/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8563
    license: Freeware (non-commercial redistribution permitted)
    rights_holder: Wim van Beusekom
    permission: >-
      Captured from the unchanged mac-chess-501.hqx archive running in Systemless.
---

![MacChess 5.0.1 gameplay](incoming/macchess-501/gameplay.png)

**MacChess 5.0.1** is a 1998 PowerPC-native freeware chess program by Wim van
Beusekom. It features a master-strength chess engine, a 66,022-move opening book
with ECO classification, multiple piece sets and board sizes, EPD/PGN import and
export, animated game playback, and configurable time controls.
