---
id: battletanks-212
kind: game
title: BattleTanks 2.12
summary: >-
  Classic Macintosh 68K artillery game by Niklas Frykholm in which up to 10
  players battle across destructible hilly terrain using 16 weapons while
  adjusting firing angle, power, and wind compensation.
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
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: e3daf6452
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged BattleTanks 2.12 BinHex
      archive (BattleTanks 2.12.1) on 68K at 800x600. Boots cleanly to the
      playfield and weapon bar, opens File -> New... player setup dialog,
      starts a 2-player match, adjusts Angle and Power controls, fires via
      Tank -> FIRE! for both players, and advances to the next turn showing
      both tanks and craters on the rolling green terrain across 390 frontend
      ticks (906 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7723
runtime:
  executable_path: BattleTanks 2.12.1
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
    - https://github.com/benletchford/systemless/issues/7723
    license: Shareware
    rights_holder: Niklas Frykholm
    permission: >-
      Shareware submitted directly by author Niklas Frykholm to the public
      Info-Mac archive as part of the Niklas Frykholm ShareWare package ($5
      registration).
    notes: >-
      Original BinHex-encoded archive containing BattleTanks 2.12.1 (73,566
      bytes, SHA-256 983ed243035bb06f4587067c707401bae35e9f3aed56d3e5872bf57e6f4ef1c5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/battletanks-212/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7723
    rights_holder: Niklas Frykholm
    permission: >-
      Fresh Systemless capture from the freely redistributable BattleTanks 2.12
      Macintosh shareware distribution.
    notes: >-
      800-by-580 content-only 68K gameplay capture showing BattleTanks 2.12
      during a 2-player round with both tanks positioned on destructible green
      hills, craters from fired artillery, commander portrait, wind indicator,
      and angle/power HUD, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
- https://github.com/benletchford/systemless/issues/7723
---

![BattleTanks 2.12 gameplay](incoming/battletanks-212/gameplay.png)

BattleTanks 2.12 is a classic Macintosh 68K artillery game by Niklas Frykholm.
Up to 10 players take turns choosing from 16 weapons and dialing in firing
angle and power against shifting wind to blast opponents across destructible
hilly terrain.
