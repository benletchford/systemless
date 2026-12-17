---
id: macmastermind
kind: game
title: MacMasterMind
summary: >-
  Classic Macintosh 68K implementation of Mastermind with a wooden game board,
  3D colored pegs, and two-way play where either you or the computer cracks the
  hidden code.
developer: Pierre Ermes
publisher: Info-Mac Archive
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 1ef638bc8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacMasterMind BinHex
      archive on Classic 68K (--prefer-classic-68k). Boots directly to the
      wooden Mastermind board, accepts keyboard peg placement (keys 1-6) and
      Return submission across three consecutive guess rows, and scores each
      guess with feedback pegs across 266 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8062
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-master-mind.hqx
    expected_sha256: a48e81c082e27d0d4c6c536fbc68c602932834363030cbae5701e2b16fd126e6
    expected_size: 299038
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-master-mind.hqx
    - https://github.com/benletchford/systemless/issues/8062
    license: Freeware
    rights_holder: Pierre Ermes
    permission: >-
      Freely redistributable Info-Mac Archive submission by author Pierre Ermes
      (October 1994).
    notes: >-
      Original BinHex-encoded Compact Pro archive containing the 68K
      MacMasterMind application (299,038 bytes, SHA-256
      a48e81c082e27d0d4c6c536fbc68c602932834363030cbae5701e2b16fd126e6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macmastermind/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8062
    rights_holder: Pierre Ermes
    permission: >-
      Fresh Systemless capture from the freely redistributable MacMasterMind
      distribution.
---

**MacMasterMind** is a 1994 classic Macintosh 68K implementation of the
code-breaking board game Mastermind by Pierre Ermes, featuring a detailed
wooden board and 3D colored pegs.

Play against the computer by placing four colored pegs per row (using keys
**1**–**6** or the peg piles) and pressing **Return** or **OK** to receive
black and white feedback pegs, or switch modes to create a secret code for the
computer to crack.

![MacMasterMind gameplay screenshot](incoming/macmastermind/screenshot.png)
