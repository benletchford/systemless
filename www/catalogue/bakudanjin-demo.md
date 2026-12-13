---
id: bakudanjin-demo
kind: game
title: Bakudanjin Demo
summary: >-
  Fast-paced Japanese-style Bomberman action/puzzle game for Classic Macintosh by
  Chris Pruett and Dreamdawn. Choose from three characters with unique abilities,
  drop bombs to blast through mazes and enemies, and collect power-ups.
developer: Chris Pruett
publisher: Dreamdawn
year: 1998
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
    systemless_version: 2f8563cf6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bakudanjin Demo 1.0.1 BinHex
      archive (Bakudanjin Demo/Bakudanjin Demo 1.01) on 68K at 8-bit color depth.
      Dismisses the startup shareware notice, clicks New Game, confirms Generic
      Bakudanjin in Character Select, enters World 1: Egypt, moves down (X), drops a
      lit bomb (S), and retreats up (W) while mummies patrol and the level timer
      counts down from 200 to 197 across 925 frontend ticks (1,525 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7525
runtime:
  executable_path: Bakudanjin Demo/Bakudanjin Demo 1.01
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/bakudanjin-demo-101.hqx
    expected_sha256: 442fd8fabd68722b16e853b0b9b5b92865aa1387791d84746f1795974e78fbd6
    expected_size: 2489577
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/bakudanjin-demo-101.hqx
    - https://github.com/benletchford/systemless/issues/7525
    license: Shareware Demo
    rights_holder: Chris Pruett / Dreamdawn
    permission: >-
      Freely redistributable shareware demonstration version of Bakudanjin 1.0.1
      submitted directly to the Info-Mac archives by author Chris Pruett.
    notes: >-
      Original BinHex archive containing Bakudanjin Demo/Bakudanjin Demo 1.01
      (2,489,577 bytes, SHA-256
      442fd8fabd68722b16e853b0b9b5b92865aa1387791d84746f1795974e78fbd6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bakudanjin-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7525
    rights_holder: Chris Pruett / Dreamdawn
    permission: >-
      Fresh Systemless capture from the freely redistributable Bakudanjin Demo 1.0.1
      Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Bakudanjin Demo (v1.0.1) on 68K in
      256 colors showing World 1: Egypt with the player character, a lit bomb,
      patrolling mummies, and the bottom HUD (4 bombs, 3 lives, timer 197), with no
      Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/bakudanjin-demo-101.hqx
- https://github.com/benletchford/systemless/issues/7525
---

![Bakudanjin Demo gameplay](incoming/bakudanjin-demo/gameplay.png)

Play **Bakudanjin Demo** (v1.0.1, 1998), the classic Macintosh Bomberman-style
action/puzzle game by **Chris Pruett** and **Dreamdawn**. Choose from three
distinct characters, navigate maze worlds, blast through obstacles and enemies
with bombs, and grab power-ups.

## Getting Started

- Click **OK** on the shareware notice, then click **New Game** and choose your
  character.
- Default Player 1 controls: **W** (Up), **X** (Down), **A** (Left), **D**
  (Right), **S** (Drop Bomb), and **Space** (Special).
- Customize controls or sound options under **Edit -> Preferences...**.
