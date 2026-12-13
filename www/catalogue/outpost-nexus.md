---
id: outpost-nexus
kind: game
title: Outpost Nexus
summary: >-
  Classic 1995 68K Macintosh lunar-base defense arcade shooter by Des Courtney
  featuring Missile Command-style turret targeting, power-ups, multipliers, and mines.
developer: Des Courtney
publisher: Des Courtney
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: f8f7f8bc3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Outpost Nexus 1.1.2 BinHex
      archive (outpost-nexus-112.hqx/Outpost Nexus 1.1.2) on Classic 68K at 800x600 in
      8-bit color. Boots cleanly to the full-screen starfield title menu, starts active
      lunar-base defense gameplay on pressing P, aims the crosshair with mouse movement,
      and fires interceptors with Z/X across 301 frontend ticks (901 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7562
runtime:
  executable_path: outpost-nexus-112.hqx/Outpost Nexus 1.1.2
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 967f07d7e8a94847439019c2c490c1465c87d18d61ddf664e2dcb57a38c16de7
    size_bytes: 501710
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/outpost-nexus-112.hqx
    - https://github.com/benletchford/systemless/issues/7562
    license: Freeware
    rights_holder: Des Courtney
    permission: >-
      Freely redistributable freeware release of Outpost Nexus 1.1.2 submitted
      directly by author Des Courtney to the Info-Mac archives.
    notes: >-
      Original BinHex 68K archive containing Outpost Nexus 1.1.2 (501,710 bytes,
      SHA-256 967f07d7e8a94847439019c2c490c1465c87d18d61ddf664e2dcb57a38c16de7).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7db5fe8e64aa367cccfe2131a71ca3f325a497c0ed63ea02a8d999571dff56dd
    size_bytes: 26622
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7562
    rights_holder: Des Courtney
    permission: >-
      Fresh Systemless capture from the freely redistributable Outpost Nexus 1.1.2
      Macintosh application.
    notes: >-
      531-by-340 content-only gameplay capture of Outpost Nexus 1.1.2 on Classic 68K
      showing the lunar base domes, six defense turrets, incoming alien ship, targeting
      crosshair, and launched interceptor with no menu bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/outpost-nexus-112.hqx
- https://github.com/benletchford/systemless/issues/7562
---

Defend your lunar base in **Outpost Nexus** (1995), the classic 68K Macintosh
arcade shooter by **Des Courtney** built with Ingemar Ragnemalm's Sprite
Animation Toolkit. Shoot down incoming threats, collect power-ups, hit score
multipliers, and avoid detonating mines.

![Outpost Nexus 1.1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/7d/7db5fe8e64aa367cccfe2131a71ca3f325a497c0ed63ea02a8d999571dff56dd.png)

## Getting Started

- Press **P** on the title screen to start a game, or **K** to customize your
  cannon firing keys.
- Move the **mouse** to aim the targeting crosshair and press your cannon firing
  keys (such as **Z** / **X**) to launch interceptors from your lunar turrets.
- Press **S** to toggle sound effects or **I** to view program info.
