---
id: macski-17
kind: game
title: "MacSki 1.7"
summary: >-
  Macworld Game Hall of Fame classic Macintosh shareware skiing game by David A.
  Cook and Thomas J. Zehner (Storm Impact, Inc.), featuring over three dozen
  courses across seven skiing events, weather conditions, and a course editor.
developer: "David A. Cook and Thomas J. Zehner"
publisher: "Storm Impact, Inc."
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 91fb4679f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacSki 1.7 BinHex archive
      (MacSki v1.7/MacSki v1.7) on classic 68K. Renders the MacSki splash
      screen, displays the shareware distribution dialog, opens Brew's Ski
      Lodge, enters the Algorithmia course, and responds to mouse input with
      downhill skiing and an advancing race timer (0:02.14) across 605 frontend
      ticks (1,205 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9417
runtime:
  executable_path: "MacSki v1.7/MacSki v1.7"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mac-ski-17.hqx
    expected_sha256: 2989fe23013139c7c7839b9fe4e9711eb78937068df4d5630c962ea0146739d2
    expected_size: 1250235
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mac-ski-17.hqx
    - https://github.com/benletchford/systemless/issues/9417
    license: Shareware
    rights_holder: "Storm Impact, Inc."
    permission: >-
      Freely redistributable shareware with an explicit in-app distribution
      grant ("Copy this game! Give copies to friends, family, and associates.
      Upload to bulletin boards... Include in local user group collections.
      Copies must be unaltered and complete. Don't charge for copies or
      distribution."), submitted to the Info-Mac archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing MacSki v1.7 (1,250,235 bytes,
      SHA-256 2989fe23013139c7c7839b9fe4e9711eb78937068df4d5630c962ea0146739d2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macski-17/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9417
    rights_holder: "Storm Impact, Inc."
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      MacSki 1.7 classic Macintosh application.
    notes: >-
      Content-only 512x303 gameplay capture of MacSki 1.7 on classic 68K
      showing the skier carving down the Algorithmia course with the race timer
      running, with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mac-ski-17.hqx
- https://github.com/benletchford/systemless/issues/9417
---

![MacSki 1.7 gameplay](incoming/macski-17/screenshot.png)

Hit the slopes in **MacSki 1.7** (1996), the **Macworld Game Hall of Fame**
classic Macintosh shareware skiing game by **David A. Cook** and **Thomas J.
Zehner** (**Storm Impact, Inc.**). Choose from over three dozen courses across
seven event types — including Timer, Slalom, Giant Slalom, Downhill, Penguin
Squashing, Snowmen Bashing, and Stonehenge — and dodge trees, rocks, moguls,
and snowballs on your way to the finish.

## Controls & Features

- Click to dismiss the splash screen and distribution notice, then click the
  snow at **Brew's Ski Lodge** (or press a key) to head to the slopes.
- Move the mouse and click to start and steer your skier downhill while racing
  against the clock.
- Includes nine types of skis, adjustable weather conditions, six pages of
  illustrated help, and a built-in course editor.
