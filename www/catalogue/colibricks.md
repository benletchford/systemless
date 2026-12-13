---
id: colibricks
kind: game
title: Colibricks
summary: >-
  Physics-based classic Mac brick breaker by Michel Colman featuring rotated
  brick formations, circles and spirals, antialiased graphics, and special prize
  balloons and power-ups.
developer: Michel Colman
publisher: Michel Colman
year: 2003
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
    systemless_version: 8be46a77f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Colibricks 1.5.2 BinHex archive
      (Colibricks/Colibricks Classic) on PowerPC at 640x480 in default direct color.
      Boots cleanly to the Welcome and Settings dialogs, clicks Play, enters a player
      name, enters Level 1, launches the ball, steers the paddle, and destroys bricks
      (score 20, time bonus 9957) across 638 frontend ticks (639 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7546
runtime:
  executable_path: Colibricks/Colibricks Classic
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: ecf7f5d841b4719ecc60b5c0f900faf8d9967d0549f4059266b1a4e093b09fa1
    size_bytes: 2830261
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/colibricks-152.hqx
    - https://github.com/benletchford/systemless/issues/7546
    license: Shareware
    rights_holder: Michel Colman
    permission: >-
      Freely redistributable shareware demo release of Colibricks 1.5.2 (6 playable
      levels) submitted directly by author Michel Colman to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Colibricks/Colibricks Classic (2,830,261
      bytes, SHA-256 ecf7f5d841b4719ecc60b5c0f900faf8d9967d0549f4059266b1a4e093b09fa1).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f21be03cc14e43272a27371ba2c8713ade215d5189ead5543f370dcc68e6f325
    size_bytes: 550900
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7546
    rights_holder: Michel Colman
    permission: >-
      Fresh Systemless capture from the freely redistributable Colibricks 1.5.2
      Macintosh application.
    notes: >-
      640-by-480 full-screen content-only gameplay capture of Colibricks on PowerPC
      showing rotated blue brick formations, red brick wall, special effect bricks,
      score HUD, and paddle in Level 1 with no menu bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/colibricks-152.hqx
- https://github.com/benletchford/systemless/issues/7546
---

![Colibricks gameplay](https://assets.systemless.org/catalogue/media/sha256/f2/f21be03cc14e43272a27371ba2c8713ade215d5189ead5543f370dcc68e6f325.png)

Play **Colibricks** (2003), the physics-based classic Macintosh brick-breaking
game by **Michel Colman**. Bounce balls off rotated bricks, circles, and
spirals with accurate corner physics, collect prize balloons, and clear 6
playable shareware demo levels.

## Getting Started

- Press **Return** or click **OK** to dismiss the first-run Welcome and
  Settings dialogs.
- Click **Play**, enter a player name, and press **Return** to start Level 1.
- Move the mouse to steer the paddle, click to launch the ball or fire the
  laser, and press **Space** to nudge the board.
