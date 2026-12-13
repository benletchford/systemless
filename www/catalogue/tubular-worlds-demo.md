---
id: tubular-worlds-demo
kind: game
title: Tubular Worlds Demo
summary: >-
  Classic 256-color Macintosh side-scrolling arcade shoot-'em-up by Creative
  Game Design and Dongleware. Pilot your starfighter through a cyber-cavern
  zone packed with enemy formations, ground turrets, and boss encounters.
developer: Creative Game Design
publisher: Dongleware Verlags GmbH
year: 1994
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
    systemless_version: 9c9f26907
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Tubular Worlds Demo BinHex
      archive (Tubular Worlds™ Demo/Tubular Worlds™ Demo) on Classic 68K in 8-bit
      color. Opens Options -> Double Window Size (640x400) and File -> New game,
      transitions through GET READY into active side-scrolling cavern gameplay
      with player ship, enemy formations, turrets, scrolling terrain, and HUD,
      and responds to keyboard input across 720 frontend ticks (1,250 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7513
runtime:
  executable_path: Tubular Worlds™ Demo/Tubular Worlds™ Demo
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e31d6fc20819669b9039b40c47a33400cd9aad0a0cec6488d2450bc2750d5ca6
    size_bytes: 1606189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tubular-worlds-demo.hqx
    - https://github.com/benletchford/systemless/issues/7513
    license: Demo
    rights_holder: Dongleware Verlags GmbH
    permission: >-
      Freely redistributable demo submitted directly to the Info-Mac Stanford
      archives by Thomas Zeier (Dongleware), including one zone of free play.
    notes: >-
      Original BinHex archive containing Tubular Worlds™ Demo/Tubular Worlds™ Demo
      (1,606,189 bytes, SHA-256
      e31d6fc20819669b9039b40c47a33400cd9aad0a0cec6488d2450bc2750d5ca6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f7cd3c3b00ee2be487faab704c01e3de70054689b5a9f1121b3d59c78c660a67
    size_bytes: 22380
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7513
    rights_holder: Dongleware Verlags GmbH
    permission: >-
      Fresh Systemless capture from the freely redistributable Tubular Worlds
      Demo Macintosh application.
    notes: >-
      640-by-400 content-only gameplay capture of Tubular Worlds Demo (Double
      Window Size) showing the player starfighter, enemy formation, cavern
      terrain, turrets, and HUD, with no Classic Mac menu bar, window title bar,
      or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tubular-worlds-demo.hqx
- https://github.com/benletchford/systemless/issues/7513
---

![Tubular Worlds Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/f7/f7cd3c3b00ee2be487faab704c01e3de70054689b5a9f1121b3d59c78c660a67.png)

Play **Tubular Worlds Demo** (1994), a classic 256-color Macintosh
side-scrolling arcade shoot-'em-up by **Creative Game Design** and
**Dongleware Verlags GmbH** (publisher of *Oxyd* and *Per.Oxyd*). Fly your
starfighter through a full playable cyber-cavern demo zone packed with enemy
formations, ground turrets, power-ups, and a Warlord boss encounter.

## Controls

- **File → New game (`⌘N`)** — Start a new game
- **Options → Double Window Size (`⌘D`)** — Toggle 2× (640×400) display
- **Options → Inputs…** — Configure keyboard or mouse controls
- **Arrow keys / Mouse** — Steer starfighter
- **Space / Mouse button** — Fire weapons
