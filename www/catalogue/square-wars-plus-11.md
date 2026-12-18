---
id: square-wars-plus-11
kind: game
title: Square Wars Plus 1.1.0
summary: >-
  Classic 1995 Macintosh 68K Dots & Boxes board game by Steve Goldberg supporting
  one-player human-versus-computer and two-player modes with configurable timers
  and custom color markers.
developer: Steve Goldberg
publisher: Steve Goldberg
year: 1995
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
    systemless_version: 06ceaba6b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged square-wars-plus-11.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Boots Square Wars Plus 1.1.0,
      opens and dismisses the About dialog, renders the 5x5 dot grid and status window,
      and completes player and computer moves including square capture and score
      updates across 265 frontend ticks (832 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8228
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
    sha256: 9b54ad8ef4f9b1f65b3c72af461afc2496227453fbedc1be048de30cc9b7752a
    size_bytes: 154498
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/square-wars-plus-11.hqx
    - https://github.com/benletchford/systemless/issues/8228
    license: Shareware
    rights_holder: Steve Goldberg
    permission: >-
      Shareware ($5 registration) uploaded directly by the author Steve Goldberg to
      the Info-Mac Archive on 1 August 1995 for public distribution.
    notes: >-
      Original BinHex-encoded archive square-wars-plus-11.hqx (154,498 bytes, SHA-256
      9b54ad8ef4f9b1f65b3c72af461afc2496227453fbedc1be048de30cc9b7752a) containing the
      68K Square Wars Plus 1.1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 593c5cf8e1a85a610ac237fc89aead2e669fc94ec220dab983af1efb51898eae
    size_bytes: 1414
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8228
    license: Shareware
    rights_holder: Steve Goldberg
    permission: >-
      Gameplay screenshot captured directly from Square Wars Plus 1.1.0 running in
      Systemless and cropped to the game windows.
---

![Square Wars Plus 1.1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/59/593c5cf8e1a85a610ac237fc89aead2e669fc94ec220dab983af1efb51898eae.png)

**Square Wars Plus 1.1.0** is a classic 1995 Macintosh 68K Dots & Boxes strategy
game by Steve Goldberg. Players take turns connecting adjacent dots horizontally
or vertically; completing the fourth side of a square claims it with your color
marker and grants an extra turn.

Play against the computer or a second human player, customize player markers from
the **Player One Marker** and **Player Two Marker** menus, and optionally enable
per-move time limits from the **Square Wars Plus** menu.
