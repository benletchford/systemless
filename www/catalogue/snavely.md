---
id: snavely
kind: game
title: Snavely!
summary: >-
  Original classic Mac arcade game by Karl Bunker. Steer two wriggly snakes—blue
  and red—across a grid, cross their paths to lay eggs, and guide both snakes
  through the snakehole to advance through increasingly challenging levels.
developer: Karl Bunker
publisher: Karl Bunker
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
    systemless_version: 013951e2a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Snavely 1.0.4 BinHex archive
      (Snavely!/Snavely! 1.0.4) on Classic 68K at 640x480 in 8-bit color depth. Boots
      cleanly to the splash screen, dismisses the unregistered reminder with Not Yet,
      starts Level 1 via File -> New Game, dismisses the Level 1 briefing dialog, and
      steers the blue snake right with Right Arrow while both snakes slither across the
      board across 715 frontend ticks (1,287 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7544
runtime:
  executable_path: Snavely!/Snavely! 1.0.4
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
    sha256: 7cf09367f20e8109809d2b0b158dd61f7179c1b5e7889f0a0a3282dd5af330da
    size_bytes: 1354833
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/snavely-104.hqx
    - https://github.com/benletchford/systemless/issues/7544
    license: Shareware
    rights_holder: Karl Bunker
    permission: >-
      Freely redistributable shareware release of Snavely! 1.0.4 submitted directly
      by author Karl Bunker to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Snavely!/Snavely! 1.0.4 (1,354,833 bytes,
      SHA-256 7cf09367f20e8109809d2b0b158dd61f7179c1b5e7889f0a0a3282dd5af330da).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 550a5e6856409121881713efe084e61da99e29be8718c1ec19aba5cae4027fdf
    size_bytes: 85296
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7544
    rights_holder: Karl Bunker
    permission: >-
      Fresh Systemless capture from the freely redistributable Snavely! 1.0.4
      Macintosh application.
    notes: >-
      640-by-460 content-only gameplay capture of Snavely! on Classic 68K in 256
      colors showing the wood-framed granite grid, blue and red snakes in motion,
      directional indicators, and score HUD, cropped below the 20-pixel Classic Mac menu bar
      with no window title bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/snavely-104.hqx
- https://github.com/benletchford/systemless/issues/7544
---

![Snavely! gameplay](https://assets.systemless.org/catalogue/media/sha256/55/550a5e6856409121881713efe084e61da99e29be8718c1ec19aba5cae4027fdf.png)

Play **Snavely!** (1995), the original classic Macintosh arcade game by
**Karl Bunker**. Control two big-nosed, wriggly snakes—blue and red—across a
wood-framed board, keep them from wandering off the edges, and cross their paths
to create eggs and open the snakehole to the next level.

## Getting Started

- Click the splash screen, then click **Not Yet** to dismiss the shareware
  reminder.
- Choose **File -> New Game** (`Command-N`) and dismiss the Level 1 briefing to
  begin.
- Steer the blue and red snakes with the keyboard (solo or two-player
  cooperative) to cross their paths and create eggs, then guide both snakes
  through the snakehole at the top of the board.
- Complete instructions and customizable controls are available from the Apple
  and **Options** menus.
