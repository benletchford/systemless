---
id: super-ships-ii-100
kind: game
title: Super Ships II 1.0.0
summary: >-
  Classic Macintosh 68K polygon-based space combat game by Brett Crain featuring
  20 multi-layer polygon ships, zero-to-two-player arena battles, and a custom
  Poly-Graphics engine.
developer: Brett Crain
publisher: Brett Crain
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: ca7aa0eca
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Super Ships II 1.0.0 BinHex
      archive (SS II ƒ/SS II) on 68K at 800x600. Boots to the Super Ships II title
      screen, opens the shareware notice dialog, enters the 20-ship polygon selector
      via Not Yet, selects Falcon vs Demon, starts Round 1, and runs live polygon
      space combat with weapon fire and shield/energy bars across 600 frontend ticks
      (1,200 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7733
runtime:
  executable_path: SS II ƒ/SS II
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/super-ships-ii-100.hqx
    expected_sha256: 37503d811ecf739cd52f03979c4f9acf1dbafd3e47a4e950e451126eb707232b
    expected_size: 105454
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/super-ships-ii-100.hqx
    - https://github.com/benletchford/systemless/issues/7733
    license: Shareware
    rights_holder: Brett Crain
    permission: >-
      Shareware ($15 US registration, playable unregistered version) submitted to
      the public Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive containing Super Ships II 1.0.0 (105,454
      bytes, SHA-256
      37503d811ecf739cd52f03979c4f9acf1dbafd3e47a4e950e451126eb707232b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/super-ships-ii-100/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7733
    rights_holder: Brett Crain
    permission: >-
      Fresh Systemless capture from the freely redistributable Super Ships II 1.0.0
      Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only 68K gameplay capture showing Super Ships II 1.0.0
      mid-battle with Falcon facing Demon's red energy ring attack across the
      starfield with HUD bars visible, excluding host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/super-ships-ii-100.hqx
- https://github.com/benletchford/systemless/issues/7733
---

Super Ships II 1.0.0 is a classic Macintosh 68K space combat game by Brett Crain.
Choose from 20 ships built with its lightweight multi-layer Poly-Graphics engine
and battle AI or a second player across a starfield arena.
