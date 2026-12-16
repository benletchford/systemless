---
id: clash-of-the-dark
kind: game
title: Clash of the Dark
summary: >-
  Classic 68K Macintosh two-player 256-color one-on-one martial arts fighting
  game by Slipped Disk Software featuring jump kicks, magic moves, and
  fatalities.
developer: John Dalgliesh, Richard Salter, Marc Lane
publisher: Slipped Disk Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 2b9e87c4d
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Clash of the Dark BinHex archive (Dark folder/Clash/Dark) on Classic 68K at 8-bit color depth (screen_depth: 8). Advances through the warning and developer splash screens to the title menu, enters the 256-color combat arena via START, moves both fighters across the arena via keyboard controls (D and J), and renders punch and kick attack animations across 580 frontend ticks (1,180 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7989
runtime:
  executable_path: Dark folder/Clash/Dark
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/clash-of-the-dark.hqx
    expected_sha256: 6771adb398c5a102b800fa592fbc4ccb059c7e13b8a0b251fb33ea5bb58dc149
    expected_size: 549742
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/clash-of-the-dark.hqx
    - https://github.com/benletchford/systemless/issues/7989
    license: Freeware
    rights_holder: Slipped Disk Software
    permission: >-
      Freely redistributable Info-Mac archive submitted by John Dalgliesh
      (Slipped Disk Software).
    notes: >-
      Original BinHex-encoded Macintosh archive containing Dark folder/Clash/Dark
      (549,742 bytes, SHA-256
      6771adb398c5a102b800fa592fbc4ccb059c7e13b8a0b251fb33ea5bb58dc149).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/clash-of-the-dark/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7989
    rights_holder: Slipped Disk Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Clash of the Dark
      distribution.
    notes: >-
      434-by-290 content-only 68K 8-bit gameplay capture showing both martial
      arts fighters in the stone-framed arena mid-punch with health bars and
      title banner, excluding emulator letterboxing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/clash-of-the-dark.hqx
- https://github.com/benletchford/systemless/issues/7989
---

Clash of the Dark is a 1995 classic 68K Macintosh one-on-one martial arts
fighting game by Slipped Disk Software (John Dalgliesh, Richard Salter, and
Marc Lane), featuring 256-color graphics, jump kicks, magic moves, and
fatalities.

![Clash of the Dark gameplay](incoming/clash-of-the-dark/gameplay.png)

Click through the opening screens and choose **START** to enter a best-of-three
bout. Player 1 moves with **A**/**D**, jumps with **Q**/**W**/**E**, punches
with **S**, and kicks with **Space**; Player 2 uses **J**/**L**, **U**/**I**/**O**,
**K**, and **Esc** (or the numeric keypad).
