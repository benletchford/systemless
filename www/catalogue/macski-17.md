---
id: macski-17
kind: game
title: MacSki 1.7
summary: >-
  Classic Macintosh downhill skiing arcade game by Storm Impact where you race
  down color-coded slopes, weave past trees and boulders, and collect time bonuses.
developer: David A. Cook and Thomas J. Zehner
publisher: Storm Impact, Inc.
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: feb0a9d20
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-ski-17.hqx archive on
      Classic 68K at 800x600. Boots cleanly to the MacSki splash screen, dismisses the
      welcome/distribution dialog to Brew's Ski Lodge (Algorithmia), enters the slope on
      Space, and responds to Down arrow and mouse steering across 505 frontend ticks
      (1,105 guest ticks) with zero budget-exhausted frames, advancing the run timer from
      0:00.00 to 0:02.46.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8423
runtime:
  executable_path: MacSki v1.7/MacSki v1.7
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 2989fe23013139c7c7839b9fe4e9711eb78937068df4d5630c962ea0146739d2
    size_bytes: 1250235
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mac-ski-17.hqx
    - https://github.com/benletchford/systemless/issues/8423
    license: Shareware
    rights_holder: Storm Impact, Inc.
    permission: >-
      Classic Macintosh shareware skiing game (MacSki v1.7 by David A. Cook and
      Thomas J. Zehner, Storm Impact, Inc.). The in-app Distribution notice explicitly
      grants permission to copy and redistribute the unaltered, complete package free of
      charge including courses, sound, and color files.
    notes: >-
      Original BinHex-encoded StuffIt archive mac-ski-17.hqx (1,250,235 bytes,
      SHA-256 2989fe23013139c7c7839b9fe4e9711eb78937068df4d5630c962ea0146739d2) containing
      MacSki v1.7/MacSki v1.7 along with its bundled courses, color art, and sound files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c85ac5378e67f6bd79bedabe9c6778de833bc5c31d5278e73f06eca38fbea0f0
    size_bytes: 1662
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8423
    license: Shareware
    rights_holder: Storm Impact, Inc.
    permission: Captured from the unchanged mac-ski-17.hqx archive running in Systemless.
---

![MacSki 1.7 gameplay](https://assets.systemless.org/catalogue/media/sha256/c8/c85ac5378e67f6bd79bedabe9c6778de833bc5c31d5278e73f06eca38fbea0f0.png)

**MacSki 1.7** is a Classic Macintosh downhill skiing arcade game by David A. Cook
and Thomas J. Zehner (Storm Impact, Inc.). Choose a course from Brew's Ski Lodge,
carve down the mountain with the mouse or keyboard, dodge trees and rocks, and
collect stopwatches and bonuses on your way to the finish line.
