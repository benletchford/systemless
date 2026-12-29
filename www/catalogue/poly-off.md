---
id: poly-off
kind: game
title: Poly-Off 1.02
summary: >-
  Classic Macintosh solitaire lights-out puzzle game by S. T. Han featuring six
  square and hexagonal boards where clicking a sphere toggles its colour and
  that of its switch-shaped neighbours until every piece is turned grey.
developer: S. T. Han
publisher: Info-Mac Archive
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 8a13ba749
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged poly-off-102.hqx archive
      on Classic 68K. Verifies clean startup into the shareware notice and
      6-board selector dialog, launching the 5x5 square puzzle board, and
      executing three switch moves that toggle the target spheres and their
      cross-shaped neighbours, incrementing Moves to 3 and updating Left from
      15 to 14 across 210 frontend ticks (810 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8674
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-off-102.hqx
    expected_sha256: baa7014162ae66dac6b964f8e1c56327c898ccef604c394d6dca3e1bb7e853f0
    expected_size: 214032
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/poly-off-102.hqx
    - https://github.com/benletchford/systemless/issues/8674
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Submitted by the author (S. T. Han) for public shareware distribution via
      the Info-Mac Archive (game/brd/poly-off-102.hqx, 1996).
    notes: >-
      Original BinHex archive poly-off-102.hqx (214,032 bytes, SHA-256
      baa7014162ae66dac6b964f8e1c56327c898ccef604c394d6dca3e1bb7e853f0)
      containing the Poly-Off 1.02 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poly-off/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8674
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Captured from the unchanged poly-off-102.hqx archive running in
      Systemless.
---

![Poly-Off 1.02 gameplay](incoming/poly-off/gameplay.png)

**Poly-Off 1.02** is a classic Macintosh solitaire lights-out puzzle game by
S. T. Han (1996). Choose from six square and hexagonal boards, then click
spheres to toggle them and their switch-pattern neighbours between red and grey
until every piece on the board is turned grey.
