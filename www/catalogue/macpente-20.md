---
id: macpente-20
kind: game
title: MacPente 2.0
summary: >-
  Classic Macintosh shareware implementation of the board game Pente. Win by
  lining up five stones in a row or capturing five pairs of your opponent's
  stones across three modes of play and three difficulty levels.
developer: Fred Moulden, Jr.
publisher: Fred Moulden, Jr.
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: ea0310f04
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged pente.hqx archive on
      Classic 68K. Verifies clean startup through the shareware and Test Drive
      dialogs into the 19x19 Pente board, interactive stone placement across
      moves 001–003 for White and Black, tournament opening rule enforcement,
      move-list updates, and sound feedback across 455 frontend ticks (1055
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8635
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
    expected_sha256: 5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184
    expected_size: 36162
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
    - https://github.com/benletchford/systemless/issues/8635
    license: Shareware (Info-Mac distribution)
    rights_holder: Fred Moulden, Jr.
    permission: >-
      Distributed as shareware ($10 registration with playable Test Drive mode)
      via the Info-Mac Archive (submitted December 1992).
    notes: >-
      Original BinHex archive pente.hqx (36,162 bytes, SHA-256
      5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184)
      containing macpente2.0.cpt/MacPente v2.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macpente-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8635
    license: Shareware (Info-Mac distribution)
    rights_holder: Fred Moulden, Jr.
    permission: >-
      Captured from the unchanged pente.hqx archive running in Systemless.
---

![MacPente 2.0 gameplay](incoming/macpente-20/gameplay.png)

**MacPente 2.0** is a classic Macintosh shareware version of the strategy board
game Pente by Fred Moulden, Jr. Click **Test Drive** and **Continue** on the
startup dialogs to enter the 19×19 board, where you win by aligning five stones
in a row or capturing five pairs of your opponent's stones.
