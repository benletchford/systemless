---
id: battle-tanks-212
kind: game
title: BattleTanks 2.12
summary: >-
  Classic Macintosh 68K artillery game by Niklas Frykholm where up to 10 players
  battle across destructible rolling hills using 16 different weapons, wind
  physics, and adjustable angle and power controls.
developer: Niklas Frykholm
publisher: Niklas Frykholm
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 2746c87ba
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged BattleTanks 2.12 BinHex
      archive on Classic 68K at 800x600. Launches cleanly with File, Edit, Tank,
      and Game Speed menus; starts a 2-player match via File -> New...; adjusts
      aim angle and power; fires both players' weapons via Tank -> FIRE! to
      launch projectiles across the destructible hills, carving a crater and
      advancing cleanly to turn 2 across 473 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7928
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
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
    expected_sha256: 983ed243035bb06f4587067c707401bae35e9f3aed56d3e5872bf57e6f4ef1c5
    expected_size: 73566
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
    - https://github.com/benletchford/systemless/issues/7928
    license: Shareware
    rights_holder: Niklas Frykholm
    permission: >-
      Author-submitted Info-Mac shareware release (21 Feb 1995) distributed as part
      of the Niklas Frykholm Shareware Package.
    notes: >-
      Original BinHex-encoded Classic 68K Macintosh application BattleTanks 2.12.1
      by Niklas Frykholm (73,566 bytes, SHA-256
      983ed243035bb06f4587067c707401bae35e9f3aed56d3e5872bf57e6f4ef1c5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/battle-tanks-212/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7928
    rights_holder: Niklas Frykholm
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      BattleTanks 2.12 Macintosh Info-Mac distribution.
    notes: >-
      800-by-580 content-only Classic 68K gameplay capture showing two tanks on
      opposite rolling hills after the first salvo carved a crater, with the
      commander portrait, wind indicator, angle/power controls, and selected
      weapon icon, excluding the Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
- https://github.com/benletchford/systemless/issues/7928
---

BattleTanks 2.12 is a 1995 Classic Macintosh artillery game by Niklas Frykholm.
Start a match for up to 10 players from `File -> New...`, choose from 16
weapons, adjust your angle and power while accounting for the wind, and select
`Tank -> FIRE!` (or `Command-F`) to launch simultaneous salvos across
destructible rolling hills.

![BattleTanks 2.12 gameplay](incoming/battle-tanks-212/gameplay.png)
