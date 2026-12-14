---
id: breaker-150
kind: game
title: Breaker 1.5.0
summary: >-
  Classic Macintosh arcade game by Tom Spreen blending Centipede and Pac-Man
  where you guide OG across an ever-changing playing field collecting items and
  dodging hazards.
developer: Tom Spreen
publisher: Tom Spreen
year: 1996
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
    systemless_version: 0a9647426
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Breaker 1.5.0 BinHex archive
      (breaker-150.hqx) on Classic 68K. Dismisses the Breaker 1.5.0 splash screen,
      starts a New Game from the File menu, moves OG with arrow keys (Right, Down,
      Left) across the playing field, increases Score from 0 to 132, and runs 680
      frontend ticks (1,247 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7651
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/breaker-150.hqx
    expected_sha256: 5bdf88ec2148337d684759f32f175d3c8eaa0e756224915d257b906f10c1b88f
    expected_size: 387149
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/breaker-150.hqx
    - https://github.com/benletchford/systemless/issues/7651
    license: Shareware
    rights_holder: Tom Spreen
    permission: >-
      Shareware release submitted directly by the author Tom Spreen
      (TomSpreen@aol.com) to the public Info-Mac archive
      (/info-mac/game/arc/breaker-150.hqx) for free public distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Breaker 1.5.0 (Classic 68K)
      and documentation (387,149 bytes, SHA-256
      5bdf88ec2148337d684759f32f175d3c8eaa0e756224915d257b906f10c1b88f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/breaker-150/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7651
    rights_holder: Tom Spreen
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Breaker 1.5.0
      Macintosh distribution.
    notes: >-
      798-by-558 content-only Classic 68K gameplay capture showing Breaker 1.5.0
      with OG in the center of the dynamic playing field, Score 132, Status Normal,
      and Ogs 2, excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/breaker-150.hqx
- https://github.com/benletchford/systemless/issues/7651
---

![Breaker 1.5.0 gameplay](incoming/breaker-150/gameplay.png)

Breaker 1.5.0 is a classic Macintosh arcade game by Tom Spreen that blends
Centipede and Pac-Man. Guide OG across a dynamic, ever-changing playing field
using the arrow keys or keypad, collecting items and dodging hazards as the
action speeds up.
