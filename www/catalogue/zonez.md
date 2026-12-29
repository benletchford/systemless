---
id: zonez
kind: game
title: Zonez
summary: >-
  Classic Macintosh grid deduction game by Andrew Walters where you probe
  intersections on an 8x8 board, reading color-coded pin clues to locate hidden
  targets in as few turns as possible.
developer: Andrew Walters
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
    systemless_version: f06fdfdff
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged zonez.hqx archive on
      Classic 68K. Verifies clean startup into the Zonez grid window, opening
      the About dialog and Game difficulty menu, and placing five probes on the
      grid that render blue and red pins and increment the turn counter to
      Turns 5 across 295 frontend ticks (895 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8665
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/zonez.hqx
    expected_sha256: 255da6006ed085b08bec4c532a1822457cb97e78219f888a999ed673e41a8532
    expected_size: 25515
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/zonez.hqx
    - https://github.com/benletchford/systemless/issues/8665
    license: Freeware (Info-Mac distribution)
    rights_holder: Andrew Walters
    permission: >-
      Submitted by the author (Andrew Walters) for public distribution via the
      Info-Mac Archive (game/brd/zonez.hqx, 1996).
    notes: >-
      Original BinHex archive zonez.hqx (25,515 bytes, SHA-256
      255da6006ed085b08bec4c532a1822457cb97e78219f888a999ed673e41a8532)
      containing the Zonez 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/zonez/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8665
    license: Freeware (Info-Mac distribution)
    rights_holder: Andrew Walters
    permission: >-
      Captured from the unchanged zonez.hqx archive running in Systemless.
---

![Zonez gameplay](incoming/zonez/gameplay.png)

**Zonez** is a classic Macintosh grid deduction game by Andrew Walters (1996).
Click intersections on the grid to place probes and use the color-coded pins
to deduce hidden targets in as few turns as possible across four difficulty
levels in the **Game** menu.
