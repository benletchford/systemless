---
id: crazy-car
kind: game
title: CrazyCar
summary: >-
  Overhead rotating-track PowerPC car racing game by Ben Roughton. Race solo
  against the clock or split-screen with two players across customizable tracks and
  display settings.
developer: Ben Roughton
publisher: Ben Roughton
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 4ec6063d9
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged CrazyCar 1.2 BinHex archive
      (CrazyCar 1.2 release/CrazyCar 1.2) on PowerPC at 640x480 in 8-bit color depth.
      Boots cleanly to the title screen, starts a One Player Game on clicking the menu orb,
      accelerates down the track with f, steers smoothly with z, and advances the lap
      timer from 2.22 to 3.69 across 370 frontend ticks (370 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7537
runtime:
  executable_path: CrazyCar 1.2 release/CrazyCar 1.2
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 971a43d741a6e1898f114113e43abaeedbcacca1c1baca1d6a283a81e901c413
    size_bytes: 783627
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/crazy-car-12.hqx
    - https://github.com/benletchford/systemless/issues/7537
    license: Freeware
    rights_holder: Ben Roughton
    permission: >-
      Freely redistributable charityware/freeware release of CrazyCar v1.2 submitted
      directly by author Ben Roughton to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing CrazyCar 1.2 release/CrazyCar 1.2 (783,627
      bytes, SHA-256 971a43d741a6e1898f114113e43abaeedbcacca1c1baca1d6a283a81e901c413).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 977284ff81147637b05603aef14e2eb5babb3f03582662c2f8ad96cdd24dec85
    size_bytes: 198040
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7537
    rights_holder: Ben Roughton
    permission: >-
      Fresh Systemless capture from the freely redistributable CrazyCar 1.2 Macintosh
      application.
    notes: >-
      640-by-480 content-only gameplay capture of CrazyCar on PowerPC in 256 colors
      showing the overhead rotating race track, player car steering through a curve, and
      live lap timer HUD, with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/crazy-car-12.hqx
- https://github.com/benletchford/systemless/issues/7537
---

![CrazyCar gameplay](https://assets.systemless.org/catalogue/media/sha256/97/977284ff81147637b05603aef14e2eb5babb3f03582662c2f8ad96cdd24dec85.png)

Play **CrazyCar** (1999), the overhead rotating-track PowerPC car racing game
by **Ben Roughton**. Race solo against the clock or compete in two-player
split-screen mode across twisting circuits bordered by grass and water.

## Getting Started

- Click the orb next to **One Player Game** or **Two Player Game** on the title
  screen to start racing.
- Default Player 1 controls: **F** to accelerate, **C** to brake/reverse, **Z**
  to steer left, and **X** to steer right.
- Default Player 2 controls: **8** to accelerate, **5** to brake/reverse, **4**
  to steer left, and **6** to steer right.
- Open **Options** from the title screen to change the number of laps, display
  size, track file, or custom keyboard controls.
