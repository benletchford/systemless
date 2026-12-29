---
id: simon-10
kind: game
title: Simon 1.0
summary: >-
  Classic Macintosh freeware electronic memory game by Fernando Lagos inspired
  by Simon, where you watch and repeat increasingly long sequences of colored
  light-up pads.
developer: Fernando Lagos
publisher: Info-Mac Archive
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 7f1843421
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged simon-10.hqx archive on
      PowerPC. Verifies clean startup into the four-pad Simon board, clicking
      PLAY to start Round 1, observing the Red pad cue illuminate, clicking the
      Red pad to repeat the cue, and advancing to Round 2 across 230 frontend
      ticks (230 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8657
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/simon-10.hqx
    expected_sha256: 16661d462cc7ac2b2597c8c2b208c8dc3a7cf3c55bb1eea33afd26753b858ef5
    expected_size: 229837
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/simon-10.hqx
    - https://github.com/benletchford/systemless/issues/8657
    license: Freeware (Info-Mac distribution)
    rights_holder: Fernando Lagos
    permission: >-
      Released as freeware and submitted directly by the author (Fernando Lagos)
      for public distribution via the Info-Mac Archive (game/simon-10.hqx,
      1997).
    notes: >-
      Original BinHex archive simon-10.hqx (229,837 bytes, SHA-256
      16661d462cc7ac2b2597c8c2b208c8dc3a7cf3c55bb1eea33afd26753b858ef5)
      containing the Simon 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/simon-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8657
    license: Freeware (Info-Mac distribution)
    rights_holder: Fernando Lagos
    permission: >-
      Captured from the unchanged simon-10.hqx archive running in Systemless.
---

![Simon 1.0 gameplay](incoming/simon-10/gameplay.png)

**Simon 1.0** is a classic Macintosh freeware memory game by Fernando Lagos.
Press **PLAY** to watch the four colored pads flash in sequence, then click the
pads in the same order to advance through progressively longer rounds across
four difficulty levels.
