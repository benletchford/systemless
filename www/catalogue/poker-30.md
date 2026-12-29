---
id: poker-30
kind: game
title: Poker 3.0
summary: >-
  Classic Macintosh 5-card draw video poker game by Robbie R. Veith with
  dual-architecture PowerPC and 68K support, card holding, betting, and sound effects.
developer: Robbie R. Veith
publisher: Info-Mac Archive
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f9adc59ca
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Poker 3.0 BinHex archive on
      PowerPC (--prefer-powerpc) and Classic 68K (--prefer-classic-68k). Launches into the
      5-card draw poker window, clicks DRAW to deduct the $50 bet and deal a fresh
      hand, clicks two cards to mark them HELD, and clicks DRAW to replace the three
      unheld cards across 350 frontend ticks (350 guest ticks on PPC, 950 guest ticks on
      68K) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8052
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 16fe248c10395996aa69aeba3d3940926a3b376c6ccd26854f362b011781c1c1
    size_bytes: 48469
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/poker-30.hqx
    - https://github.com/benletchford/systemless/issues/8052
    license: Freeware
    rights_holder: Robbie R. Veith
    permission: >-
      Freely redistributable Info-Mac Archive submission by author Robbie R. Veith
      (February 1995).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat-binary Poker PPC
      application (48,469 bytes, SHA-256
      16fe248c10395996aa69aeba3d3940926a3b376c6ccd26854f362b011781c1c1).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e4a4e0a4a7f56fdfcf04f07542d0eeff55501c07a9c3478bb01242d57b50fb5f
    size_bytes: 1402
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8052
    rights_holder: Robbie R. Veith
    permission: Fresh Systemless capture from the freely redistributable Poker 3.0 distribution.
---

**Poker 3.0** is a 1995 classic Macintosh 5-card draw video poker game by
Robbie R. Veith, distributed as a fat binary supporting both PowerPC and 68K.

Place your bet, deal a five-card hand, click any cards you want to keep, and
draw replacements to build winning poker hands.

![Poker 3.0 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/e4/e4a4e0a4a7f56fdfcf04f07542d0eeff55501c07a9c3478bb01242d57b50fb5f.png)
