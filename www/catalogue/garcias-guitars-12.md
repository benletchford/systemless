---
id: garcias-guitars-12
kind: game
title: "Garcia's Guitars 1.2"
summary: >-
  Classic 1997 Macintosh arcade game by Jason Rainbows where you guide Jerry
  around a psychedelic stadium parking lot to hug flying electric guitars,
  grab bonus goodies, and dodge patrolling cops.
developer: "Jason Rainbows' Magic Theatre Art and Design"
publisher: "Jason Rainbows' Magic Theatre Art and Design"
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: a8ee3b496
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Garcia's Guitars 1.2
      BinHex archive (Garcia's Guitars/Garcia's Guitars 1.2) on PowerPC.
      Launches to the stadium parking lot arena, starts a new game via the
      Jerry! menu, responds to click-to-start and mouse movement, hugs a
      flying electric guitar (Karma rises from 0 to 10, Bogus counts down
      from 250 to 180 on Cloud 1) across 320 frontend ticks (289 guest ticks)
      with zero budget-exhausted frames. Classic 68K slice also boots cleanly.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9283
runtime:
  executable_path: "Garcia's Guitars/Garcia's Guitars 1.2"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/garcias-guitars-12.hqx
    expected_sha256: 3ed1a10ebee83f311f288eb14d5a9bc8f7061f60d285500dd76299a9233f7223
    expected_size: 506255
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/garcias-guitars-12.hqx
    - https://github.com/benletchford/systemless/issues/9283
    license: Shareware
    rights_holder: "Jason Rainbows' Magic Theatre Art and Design"
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by
      the author Jason Rainbows (rainbow@q-net.net / rainbow@kagi.com) to
      the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Garcia's Guitars/Garcia's Guitars 1.2
      (506,255 bytes, SHA-256
      3ed1a10ebee83f311f288eb14d5a9bc8f7061f60d285500dd76299a9233f7223).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/garcias-guitars-12/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9283
    rights_holder: "Jason Rainbows' Magic Theatre Art and Design"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Garcia's Guitars 1.2 classic Macintosh application.
    notes: >-
      Content-only 512x342 gameplay capture of Garcia's Guitars 1.2 on
      PowerPC showing Jerry, flying electric guitars, patrolling cops, and
      the live Karma/Bogus/Cloud HUD after hugging a guitar, with no Classic
      Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/garcias-guitars-12.hqx
- https://github.com/benletchford/systemless/issues/9283
---

![Garcia's Guitars 1.2 gameplay](incoming/garcias-guitars-12/screenshot.png)

Guide Jerry around a psychedelic stadium parking lot in **Garcia's Guitars
1.2** (1997), **Jason Rainbows'** quirky classic Macintosh arcade game. Hug
all the flying electric guitars to advance to the next Cloud, grab bonus
goodies for extra Bogus points, and steer clear of the patrolling cops.

## Getting Started

- Open the **Jerry!** menu and choose **New Game!** (or press Command+N),
  then click inside the arena to start moving Jerry.
- Move the mouse to guide Jerry toward flying guitars and bonus items while
  avoiding the cops.
- Use **File -> What do I do?!?** for the in-game instructions and **Jerry!**
  to toggle sound or Stoned/Normal mode.
