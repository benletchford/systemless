---
id: mancala-10
kind: game
title: Mancala 1.0
summary: >-
  Classic 68K Macintosh implementation of the traditional African stone game by
  Todd Clements, featuring color stone pits, move status tracking, and human or
  computer opponents.
developer: Todd Clements
publisher: Todd Clements
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 4e32e7786
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Mancala 1.0 BinHex archive on
      68K (--prefer-classic-68k). Boots directly to the Mancala - The African Stone Game
      board, executes Player 1 (bin B, 4 stones) and Player 2 (bin G, 5 stones) moves
      with accurate pit counts, store updates, and turn transitions across 864 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8074
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: c18b1ac99dfae8935fce7f63bafc454cbd3207b372c46fb7f5823e6ac199ca74
    size_bytes: 119687
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mancala-10.hqx
    - https://github.com/benletchford/systemless/issues/8074
    license: Freeware
    rights_holder: Todd Clements
    permission: >-
      Author-submitted freeware to the Info-Mac Archive (tclement@hmc.edu, 22 May
      1994) for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the 68K Mancala 1.0
      application (119,687 bytes, SHA-256
      c18b1ac99dfae8935fce7f63bafc454cbd3207b372c46fb7f5823e6ac199ca74).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 06eb6dd997a0b3a1555368e1f7f6fd3c2ad3fe39e6c260ffc9d3ac27f18aeb58
    size_bytes: 8850
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8074
    rights_holder: Todd Clements
    permission: >-
      Fresh Systemless capture from the freely redistributable Mancala 1.0
      distribution.
---

**Mancala 1.0** is a 1994 68K Macintosh implementation of the classic African
stone game by Todd Clements. Sow stones counter-clockwise from your row of bins
into your store to outscore your opponent.

![Mancala 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/06/06eb6dd997a0b3a1555368e1f7f6fd3c2ad3fe39e6c260ffc9d3ac27f18aeb58.png)

Click a bin on your side of the board to sow its stones, or use the **Player
One** and **Player Two** menus to configure human and computer players.
