---
id: mac-master-mind
kind: game
title: MacMasterMind
summary: >-
  Classic 1994 Macintosh 68K implementation of MasterMind by Pierre Ermes,
  featuring rendered wood-grain board graphics, 3D coloured pegs, and two play modes
  where either the player or the computer cracks the hidden four-peg code.
developer: Pierre Ermes
publisher: Info-Mac Archive
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /macmastermind
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: c2548fb3d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-master-mind.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Boots to the MacMasterMind board,
      places two four-peg guesses (Red/Blue/Green/Yellow and White/Black/Red/Blue) via
      keyboard input, and receives accurate feedback pegs (1 white, then 3 white)
      across 310 frontend ticks (910 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8204
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 1ef638bc8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacMasterMind BinHex archive on
      Classic 68K (--prefer-classic-68k). Boots directly to the wooden Mastermind
      board, accepts keyboard peg placement (keys 1-6) and Return submission across three
      consecutive guess rows, and scores each guess with feedback pegs across 266
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8062
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a48e81c082e27d0d4c6c536fbc68c602932834363030cbae5701e2b16fd126e6
    size_bytes: 299038
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-master-mind.hqx
    - https://github.com/benletchford/systemless/issues/8204
    - https://github.com/benletchford/systemless/issues/8062
    license: Freeware
    rights_holder: Pierre Ermes
    permission: Author-submitted freeware uploaded by Pierre Ermes to the Info-Mac Archive on
      4 October 1994 for public redistribution.
    notes: Original BinHex-encoded archive mac-master-mind.hqx (299,038 bytes, SHA-256 a48e81c082e27d0d4c6c536fbc68c602932834363030cbae5701e2b16fd126e6)
      containing MacMasterMind for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ef5ba47c90c8bc6bb8d7af720fa5e9b6b8fb65bbb64af2ecc1bea0dfb0c8ee72
    size_bytes: 38285
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8204
    rights_holder: Pierre Ermes
    permission: >-
      Fresh Systemless capture from the freely redistributable MacMasterMind Info-Mac
      archive distribution.
    notes: >-
      188-by-318 content-only Classic 68K gameplay capture showing MacMasterMind
      mid-game after two four-peg guesses and their feedback pegs.
- id: capture-macmastermind
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f0bafb20f7e5094ebbce17625d344a78d6233fc74b34fc6af6701df246524472
    size_bytes: 46592
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8062
    rights_holder: Pierre Ermes
    permission: Fresh Systemless capture from the freely redistributable MacMasterMind distribution.
---

**MacMasterMind** is a 1994 Classic 68K Macintosh code-breaking board game
written by Pierre Ermes, featuring detailed wood-grain graphics and 3D coloured
pegs.

![MacMasterMind gameplay](https://assets.systemless.org/catalogue/media/sha256/ef/ef5ba47c90c8bc6bb8d7af720fa5e9b6b8fb65bbb64af2ecc1bea0dfb0c8ee72.png)

Crack the computer's hidden four-peg code using colour and position feedback
pegs, or switch modes to set a secret code and watch the computer deduce it.
