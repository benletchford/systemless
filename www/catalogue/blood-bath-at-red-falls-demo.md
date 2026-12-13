---
id: blood-bath-at-red-falls-demo
kind: game
title: Blood Bath at Red Falls Demo
summary: >-
  Classic Macintosh digitized light-gun arcade shooter by Underworld Software.
  Play the Graveyard Demo stage with full-screen 256-color photography, mouse
  aiming, and PowerPC native performance.
developer: Underworld Software
publisher: Underworld Software
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 82cef52c7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Blood Bath 1.92 Graveyard Demo
      BinHex archive (Blood Bath 1.92 Graveyard Demo/Blood Bath Demo PPC 1.92) on
      PowerPC at 512x384 in 8-bit color. Reaches the title screen, clicks DEMO,
      enters the Graveyard stage, aims and fires across 615 frontend ticks (615
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7509
runtime:
  screen_size: [512, 384]
  screen_depth: 8
  executable_path: Blood Bath 1.92 Graveyard Demo/Blood Bath Demo PPC 1.92
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blood-bath-192-demo.hqx
    expected_sha256: 65631fb9fd8a47fed48a0bb3ed32874a8d12deca20153c6f5658f0dd8c268ad7
    expected_size: 2971827
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blood-bath-192-demo.hqx
    - https://github.com/benletchford/systemless/issues/7509
    license: Demo
    rights_holder: Underworld Software
    permission: >-
      Freely redistributable commercial demo submitted directly to Info-Mac by
      Roger Kemper (Underworld Software) and explicitly marked "Demo Version:
      Distribute Freely" on the in-game title screen.
    notes: >-
      Original BinHex archive containing the Blood Bath 1.92 Graveyard Demo for
      PowerPC and 68K (2,971,827 bytes, SHA-256
      65631fb9fd8a47fed48a0bb3ed32874a8d12deca20153c6f5658f0dd8c268ad7).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/blood-bath-at-red-falls-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7509
    rights_holder: Underworld Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Blood Bath at Red
      Falls 1.92 Graveyard Demo Macintosh application.
    notes: >-
      512-by-384 content-only gameplay capture of the Blood Bath at Red Falls
      Graveyard Demo stage showing the first-person weapon, ammo counter, health
      badges, and bullet impact in the graveyard, with no Classic Mac menu bar,
      window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blood-bath-192-demo.hqx
- https://github.com/benletchford/systemless/issues/7509
---

![Blood Bath at Red Falls Demo gameplay](incoming/blood-bath-at-red-falls-demo/gameplay.png)

Play **Blood Bath at Red Falls Demo** (1995, version 1.92 Graveyard Demo), a
classic Macintosh digitized light-gun arcade shooter by **Underworld Software**.
Aim with the mouse to fend off attackers popping out from behind tombstones in
the digitized Graveyard stage while watching your ammo and sheriff-star health
badges.

## Controls

- **Click `DEMO`** — Start the Graveyard Demo stage from the title screen
- **Mouse** — Aim crosshair
- **Click** — Fire weapon
- **Space / Reload** — Reload when out of ammunition
