---
id: luminous-chess
kind: game
title: Luminous Chess
summary: >-
  Classic Macintosh 68K chess board by Joe Strout (1996) that illuminates every
  square in shades of red (White control), blue (Black control), and purple
  (contested squares) according to the pieces attacking it.
developer: Joe Strout
publisher: Joe Strout
year: 1996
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
    systemless_version: aa85be664
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Luminous Chess BinHex archive
      on 68K (--prefer-classic-68k). Boots cleanly to the illuminated Chess Board
      window, selects a white pawn with a green highlight border, moves it across the board
      with dynamic red/blue/purple attack-illumination recalculation, and opens the
      About dialog across 276 frontend ticks (846 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8135
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 6c550ef7cb663790047a4b00ba0ea3386dcfe2a9fe3c83d85fa950948f76ca8e
    size_bytes: 88986
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/luminous-chess.hqx
    - https://github.com/benletchford/systemless/issues/8135
    license: Freeware
    rights_holder: Joe Strout
    permission: >-
      Classic Macintosh freeware distributed via the Info-Mac Archive by J. Strout
      (UCSD, 1996).
    notes: >-
      Original BinHex-encoded archive luminous-chess.hqx (88,986 bytes, SHA-256
      6c550ef7cb663790047a4b00ba0ea3386dcfe2a9fe3c83d85fa950948f76ca8e) containing Luminous
      Chess.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: fbb004a25af6cf61f10aaa99409a440275208837d4b8622509de8ef876dfa349
    size_bytes: 7811
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8135
    rights_holder: Joe Strout
    permission: >-
      Fresh Systemless capture from the freely redistributable Luminous Chess
      freeware distribution.
---

![Luminous Chess gameplay](https://assets.systemless.org/catalogue/media/sha256/fb/fbb004a25af6cf61f10aaa99409a440275208837d4b8622509de8ef876dfa349.png)

**Luminous Chess** is a classic Macintosh 68K chess board by Joe Strout (1996)
that visualizes board control in real time.

Click any piece to select it (highlighted in green) and click a destination
square to move it. Squares glow red in proportion to White's attacking pieces,
blue for Black's attacking pieces, and purple where both sides contest control.
