---
id: virtual-pong-10
kind: game
title: Virtual Pong 1.0
summary: >-
  Classic 68K Macintosh shareware neon arcade Pong game by Toni Lääveri and
  Malcolm Software set on a green circuit-board arena.
developer: Toni Lääveri
publisher: Malcolm Software Inc.
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 2d7bb65b7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Virtual Pong 1.0 BinHex
      archive (Virtual Pong Installer/Virtual Pong 1.0 ƒ/Virtual Pong 1.0) on
      68K at 8-bit color depth (screen_depth: 8). Boots cleanly to the Virtual
      Pong title screen, clicking Play Game enters the circuit-board arena with
      both neon-green paddles and score counters, and spawns and launches the
      ball into active play across 370 frontend ticks (970 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7966
runtime:
  executable_path: Virtual Pong Installer/Virtual Pong 1.0 ƒ/Virtual Pong 1.0
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/virtual-pong-10.hqx
    expected_sha256: 44ffd9dda43a2f063d3b96a275e0f3b7254b901cc92be6ce5650338722e28206
    expected_size: 355307
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/virtual-pong-10.hqx
    - https://github.com/benletchford/systemless/issues/7966
    license: Shareware
    rights_holder: Toni Lääveri / Malcolm Software Inc.
    permission: >-
      Original Info-Mac shareware distribution by Toni Lääveri / Malcolm
      Software Inc. The in-application About dialog states: "This is SHAREWARE.
      If you like this game and decide to keep it, please pay $4 (or FIM 20)
      registration fee to us."
    notes: >-
      Original BinHex-encoded Macintosh shareware archive containing Virtual
      Pong Installer/Virtual Pong 1.0 ƒ/Virtual Pong 1.0 (355,307 bytes,
      SHA-256 44ffd9dda43a2f063d3b96a275e0f3b7254b901cc92be6ce5650338722e28206).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/virtual-pong-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7966
    rights_holder: Toni Lääveri / Malcolm Software Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Virtual Pong 1.0
      Macintosh shareware distribution.
    notes: >-
      641-by-479 content-only 68K 8-bit gameplay capture showing the neon-green
      paddles, active ball, score counters, and circuit-board arena during play,
      excluding the Classic Mac window title bar, menu bar, and desktop framing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/virtual-pong-10.hqx
- https://github.com/benletchford/systemless/issues/7966
---

Virtual Pong 1.0 is a Classic 68K Macintosh shareware arcade Pong game by Toni
Lääveri and Malcolm Software Inc. Battle across a glowing green circuit-board
arena with neon paddles, configurable options, and fast-paced rallies.

![Virtual Pong 1.0 gameplay](incoming/virtual-pong-10/gameplay.png)

Click **Play Game** on the title screen to enter the arena, or choose
**Options** and **Help** to customize settings and view the controls.
