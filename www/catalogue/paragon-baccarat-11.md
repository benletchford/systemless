---
id: paragon-baccarat-11
kind: game
title: Paragon Baccarat 1.1
summary: >-
  Classic Macintosh 68K casino card game by Nick Trout (TELLIS) simulating
  European-style Baccarat with an eight-deck shoe, live bankroll graph, and
  last-20 hand history.
developer: Nick Trout / TELLIS
publisher: Info-Mac
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: a810561e9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Paragon Baccarat 1.1
      BinHex archive on Classic 68K at 800x600. Displays the splash screen and
      shareware notice, advances to the main menu, enters [1] Play Baccarat, and
      deals two hands via [D] Place Bet & Deal with chip placement, 8-deck shoe
      card animation, Player/Banker totals, Prev 20 history, and bankroll float
      updates across 1,700 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7926
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/paragon-baccarat.hqx
    expected_sha256: a5c627588d9b6ef669d12bcfdd8af68fb48e688b05d464094dd7da9485ab58e4
    expected_size: 279710
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/paragon-baccarat.hqx
    - https://github.com/benletchford/systemless/issues/7926
    license: Shareware
    rights_holder: Nick Trout / TELLIS
    permission: >-
      Explicitly granted on the in-app splash screen (Copyright 2001, TELLIS):
      "This software and its resources are copyright protected. However, copies
      may be freely distributed providing the software is in its original
      unregistered form and any associate files are included with the copy"
    notes: >-
      Original BinHex-encoded archive of Paragon Baccarat 1.1 (279,710 bytes,
      SHA-256 a5c627588d9b6ef669d12bcfdd8af68fb48e688b05d464094dd7da9485ab58e4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/paragon-baccarat-11/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7926
    rights_holder: Nick Trout / TELLIS
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Paragon
      Baccarat 1.1 distribution.
    notes: >-
      800-by-600 content-only fullscreen Classic 68K gameplay capture showing an
      active Paragon Baccarat 1.1 hand with Player and Banker cards, $5 chip,
      8-deck shoe, Prev 20 history, and bankroll graph, with no Classic Mac menu
      bar, window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/paragon-baccarat.hqx
- https://github.com/benletchford/systemless/issues/7926
---

Paragon Baccarat 1.1 is a 2001 classic Macintosh casino card game by Nick Trout
(TELLIS). Choose `[1] Play Baccarat` from the main menu, adjust your wager with
`<` and `>`, and press `D` to place your bet and deal from an eight-deck shoe
with a live bankroll graph and 20-hand history.
