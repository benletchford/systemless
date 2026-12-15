---
id: mac-snails
kind: game
title: MacSnails
summary: >-
  Two-player Classic Macintosh light-cycle and trail-avoidance arcade game by
  Niklas Frykholm, inspired by the ZX Spectrum Snails game, with multiple obstacle
  tracks, configurable speed levels, and customizable keyboard controls.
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
    systemless_version: 02e4f6c66
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacSnails BinHex archive on
      Classic 68K at 800x600. Launches cleanly into the MacSnails window with File, Edit,
      Options, and Tracks menus; opens Options -> Control Keys..., switches speed to
      Slower, selects obstacle tracks (Dots and Alleys), starts rounds via File -> New
      Game, and responds to live keyboard steering (a/x) to change the round outcome
      across 185 frontend ticks (721 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7866
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 53600c644dab055f6ab96b1e0594b8e289a4347176e22464ba4a2028840f5a0d
    size_bytes: 19980
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mac-snails.hqx
    - https://github.com/benletchford/systemless/issues/7866
    license: Shareware
    rights_holder: Niklas Frykholm
    permission: >-
      Author-submitted Info-Mac shareware release (21 Feb 1995) distributed as part
      of the Niklas Frykholm Shareware Package.
    notes: >-
      Original BinHex-encoded Classic 68K Macintosh application MacSnails by Niklas
      Frykholm (19,980 bytes, SHA-256
      53600c644dab055f6ab96b1e0594b8e289a4347176e22464ba4a2028840f5a0d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5d3e0eb8c7aaef50d6c2c60b740310dece42c7964bfccb0f993b1d34e8cb6ab9
    size_bytes: 1497
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7866
    rights_holder: Niklas Frykholm
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware MacSnails
      Macintosh Info-Mac distribution.
    notes: >-
      450-by-266 content-only Classic 68K gameplay capture showing the Alleys
      obstacle track in MacSnails, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mac-snails.hqx
- https://github.com/benletchford/systemless/issues/7866
---

MacSnails is a two-player Classic Macintosh trail-avoidance arcade game by
Niklas Frykholm, inspired by the ZX Spectrum Snails game. Steer your snail
through seven selectable obstacle tracks—including Empty Screen, Grid, Dots,
Circles, Rectangles, Alleys, and Clouds—across five speed settings with
customizable keyboard controls.

![MacSnails gameplay](https://assets.systemless.org/catalogue/media/sha256/5d/5d3e0eb8c7aaef50d6c2c60b740310dece42c7964bfccb0f993b1d34e8cb6ab9.png)
