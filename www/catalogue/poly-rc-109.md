---
id: poly-rc-109
kind: game
title: Poly-RC 1.09
summary: >-
  Classic Macintosh 256-color falling-block puzzle game by S. T. Han where rows
  and columns of 1 to 4 colored squares drop into the well and clear in
  horizontal, vertical, or diagonal lines of three or more.
developer: S. T. Han
publisher: S. T. Han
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
    systemless_version: 44c3aa343
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged poly-rc-109.hqx archive
      on Classic 68K. Verifies clean startup to the Poly-RC splash screen,
      clicking OK to reach the game board, selecting Poly-RC -> New to start a
      new game, and spawning and dropping falling color-coded rows and columns
      with two upcoming-piece previews and score display across 400 frontend
      ticks (972 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8686
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/poly-rc-109.hqx
    expected_sha256: ae41e3c57bed03bc1d75c5e7b7992df87b274bc8816a8489ef275d6925712009
    expected_size: 304203
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/poly-rc-109.hqx
    - https://github.com/benletchford/systemless/issues/8686
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Submitted directly by the author (STH@ecl.psu.edu) for public shareware
      distribution via the Info-Mac Archive (game/arc/poly-rc-109.hqx, 1996).
    notes: >-
      Original BinHex archive poly-rc-109.hqx (304,203 bytes, SHA-256
      ae41e3c57bed03bc1d75c5e7b7992df87b274bc8816a8489ef275d6925712009)
      containing the Poly-RC 1.09 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/poly-rc-109/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8686
    license: Shareware (Info-Mac distribution)
    rights_holder: S. T. Han
    permission: >-
      Captured from the unchanged poly-rc-109.hqx archive running in
      Systemless.
---

![Poly-RC 1.09 gameplay](incoming/poly-rc-109/gameplay.png)

**Poly-RC 1.09** is a classic Macintosh 256-color falling-block puzzle game by
S. T. Han (1996). Rows and columns of 1 to 4 colored squares drop from the top
of the well; align three or more squares of the same color horizontally,
vertically, or diagonally to clear them, alongside special bomb, weight, and
radiation pieces.
