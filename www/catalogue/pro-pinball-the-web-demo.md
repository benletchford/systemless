---
id: pro-pinball-the-web-demo
kind: game
title: "Pro Pinball: The Web Demo"
summary: >-
  Classic Macintosh 3D-rendered pinball simulation by Cunning Developments,
  Empire Interactive, and MacPlay featuring realistic ball physics, full-table
  views, dot-matrix display animations, ramps, bumpers, and table nudging.
developer: Cunning Developments
publisher: Empire Interactive / MacPlay
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: d1449eb1b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Pro Pinball: The Web Demo
      BinHex archive (Pro Pinball Demo/Pro Pinball Demo) on PowerPC. Dismisses
      the 256-color mode, welcome, and flipper-control dialogs, completes the
      dot-matrix self-test (VERSION 1.50X), starts a game with S (BALL 1),
      launches the ball with Return, scores 39,630 points on the dot-matrix
      display as the ball traverses the playfield, and runs 960 frontend ticks
      (960 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7500
runtime:
  executable_path: Pro Pinball Demo/Pro Pinball Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/pro-pinball-demo.hqx
    expected_sha256: 65df45431354c6ff6995b846480fc5f717d3f3db2d99b9eb8ef61d52ee50cb33
    expected_size: 3698039
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/pro-pinball-demo.hqx
    - https://github.com/benletchford/systemless/issues/7500
    license: Demo
    rights_holder: Empire Interactive / MacPlay / Cunning Developments
    permission: >-
      Freely redistributable playable demo (up to 200,000,000 points or 5
      minutes) submitted directly to Info-Mac on 15 October 1996 by Johvan
      Scheurer (MacPlay Web / Interplay).
    notes: >-
      Original BinHex archive containing the fat (PowerPC and 68K) Pro Pinball
      Demo application (3,698,039 bytes, SHA-256
      65df45431354c6ff6995b846480fc5f717d3f3db2d99b9eb8ef61d52ee50cb33).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pro-pinball-the-web-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7500
    rights_holder: Empire Interactive / MacPlay / Cunning Developments
    permission: >-
      Fresh Systemless capture from the freely redistributable Pro Pinball: The
      Web Demo Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Pro Pinball: The Web Demo
      showing the full 3D-rendered pinball table during Ball 1 with the silver
      pinball in play and 39,630 points on the dot-matrix display, with no
      Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/pro-pinball-demo.hqx
- https://github.com/benletchford/systemless/issues/7500
---

![Pro Pinball: The Web Demo gameplay](incoming/pro-pinball-the-web-demo/gameplay.png)

Play **Pro Pinball: The Web Demo** (1996), **Cunning Developments** and
**Empire Interactive / MacPlay's** landmark classic Macintosh 3D pinball
simulation. Experience realistic ball physics, full-table views, dot-matrix
display animations, ramps, jet bumpers, and table nudging in this playable
demo (up to 200,000,000 points or 5 minutes).

## Controls

- **Return** — Dismiss startup dialogs and pull/release the plunger
- **S** — Start a new game
- **Flippers** — Configurable on startup (Left/Right Shift or custom keys)
- **P** — Pause
