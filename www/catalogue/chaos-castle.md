---
id: chaos-castle
kind: game
title: Chaos Castle
summary: >-
  Classic Macintosh multidirectional scrolling shoot-em-up by Nicky. Battle
  through randomly generated zones and levels, collect coins and bonuses, and
  unlock weapons ranging from fireballs and lasers to grenades.
developer: Nicky
publisher: Nicky
year: 1999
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
    systemless_version: fa13543b5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chaos Castle BinHex
      archive (CCastle/ChaosCastle) on 68K at 640x480 in 8-bit color depth.
      Loads backgrounds, objects, and sounds cleanly, advances past the title
      and Zone: Chaos / Level 1 briefing with Space, and plays active scrolling
      shoot-em-up frames with numpad movement and Space firing, hitting an enemy
      and incrementing score from 0 to 1 across 700 frontend ticks (1,300 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7533
runtime:
  executable_path: CCastle/ChaosCastle
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chaos-castle.hqx
    expected_sha256: 5842832819391659d2019784f0725c52a6705b062fd4ece551599f9802235a26
    expected_size: 457839
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chaos-castle.hqx
    - https://github.com/benletchford/systemless/issues/7533
    license: Shareware
    rights_holder: Nicky
    permission: >-
      Freely redistributable shareware version of Chaos Castle submitted
      directly to the Info-Mac archives by author Nicky with explicit
      redistribution permission.
    notes: >-
      Original BinHex archive containing CCastle/ChaosCastle (457,839 bytes,
      SHA-256 5842832819391659d2019784f0725c52a6705b062fd4ece551599f9802235a26).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chaos-castle/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7533
    rights_holder: Nicky
    permission: >-
      Fresh Systemless capture from the freely redistributable Chaos Castle
      Macintosh application.
    notes: >-
      640-by-460 content-only gameplay capture of Chaos Castle on 68K in 256
      colors showing the player ship firing upward at an enemy in Zone: Chaos
      Level 1 alongside the right-hand weapons and status HUD, with no Classic
      Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chaos-castle.hqx
- https://github.com/benletchford/systemless/issues/7533
---

![Chaos Castle gameplay](incoming/chaos-castle/gameplay.png)

Play **Chaos Castle** (1999), the classic Macintosh multidirectional scrolling
shoot-em-up by **Nicky**. Destroy everything in sight across randomly
generated zones and levels while collecting coins and bonuses to unlock new
weapons including fireballs, lasers, bubbles, fire, stars, and grenades.

## Getting Started

- Press **Space** on the title screen and again on the **Zone: Chaos / Level 1**
  briefing to launch into gameplay.
- Use the numeric keypad (**1**–**9**) to move in eight directions and **Space**
  to fire your main gun.
- Press **+** and **-** to select secondary weapons, and hold **Shift** while
  firing to launch a bomb.
