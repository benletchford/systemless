---
id: hearts-deluxe-50
kind: game
title: Hearts Deluxe 5.0
summary: >-
  Classic Macintosh fat-binary (PowerPC and 68K) 3D Hearts card game by Freeverse
  Software featuring animated opponents, variable skill levels, and a built-in
  tutor mode.
developer: Freeverse Software
publisher: Freeverse Software
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: fd7ea92cc
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Hearts Deluxe 5.0 BinHex
      archive (Hearts Deluxe 5.0 ƒ/Hearts Deluxe) on PowerPC at 800x600. Dismisses the splash
      screen, starts a new game via File -> New Game, selects three cards to pass
      left, clicks PASS, receives three passed cards, and advances into active trick play
      against Jen, Jet, and Hal across 825 frontend ticks (789 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7583
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: fd7ea92cc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Hearts Deluxe 5.0 BinHex
      archive (Hearts Deluxe 5.0 ƒ/Hearts Deluxe) on classic 68K at 800x600. Dismisses the
      splash screen, starts a new game via File -> New Game, selects three cards to pass
      left, clicks PASS, receives three passed cards, and advances into active trick
      play against Jen, Jet, and Hal across 825 frontend ticks (1,389 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7583
runtime:
  executable_path: Hearts Deluxe 5.0 ƒ/Hearts Deluxe
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 1c7250f17ea4cf7184226b336ae820cb8280609fb09db3db4256ccf077d3594c
    size_bytes: 2935191
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/hearts-5.hqx
    - https://github.com/benletchford/systemless/issues/7583
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Author-submitted shareware explicitly uploaded by Freeverse Software
      (santa@freeverse.com) to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Hearts Deluxe 5.0 fat binary
      (2,935,191 bytes, SHA-256
      1c7250f17ea4cf7184226b336ae820cb8280609fb09db3db4256ccf077d3594c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c582f308d8f074b860268b613434d39be29082954d0200c95a8ed33e995f1ec5
    size_bytes: 186867
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7583
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Hearts Deluxe 5.0
      Macintosh shareware application.
    notes: >-
      576-by-360 content-only PowerPC gameplay capture showing an active trick in
      progress at the 3D card table against Jen, Jet, and Hal, excluding the Classic Mac
      menu bar, window border, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/hearts-5.hqx
- https://github.com/benletchford/systemless/issues/7583
---

Play **Hearts Deluxe 5.0** (1998), **Freeverse Software's** award-winning
classic Macintosh fat-binary (PowerPC and 68K) 3D Hearts card game. Sit across
from animated opponents at a 3D green-felt table, pass three cards at the start
of each hand, and avoid taking hearts or the dreaded Queen of Spades—unless
you're shooting the moon.

![Hearts Deluxe 5.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/c5/c582f308d8f074b860268b613434d39be29082954d0200c95a8ed33e995f1ec5.png)

## Getting Started

- Click the title screen to enter the card room, then choose **File → New
  Game** (`⌘N`) to deal a hand.
- Click three cards in your hand to select them for passing, then click
  **PASS** to exchange cards and begin trick play.
- Use the **Skill Level** and **Settings** menus to adjust AI difficulty,
  opponents, and game rules.
