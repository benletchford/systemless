---
id: sumo
kind: game
title: SUMO
summary: >-
  Fast-paced 1998 Macintosh arcade action game by Stephen Linhart featuring
  surrealistic alien sumo wrestling against a learning neural-network opponent.
developer: Stephen Linhart
publisher: Stephen Linhart
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: SUMO™ 1.0.2 ƒ/SUMO™
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 230654f12
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sumo-102.hqx archive on
      68K (SUMO™ 1.0.2 ƒ/SUMO™). Boots cleanly to the splash screen, enters
      Round 1 on click, starts active play on spacebar, and responds smoothly to
      mouse movement across the arena across 555 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8956
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/sumo-102.hqx
    expected_sha256: 3dd7caac34197fdc51555b62ab0b00a4dde0ce57f134b7e143112681ddf0e1af
    expected_size: 1047284
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/sumo-102.hqx
    - https://github.com/benletchford/systemless/issues/8956
    license: Freeware (Free for personal use, author-submitted to Info-Mac)
    rights_holder: Stephen Linhart
    permission: >-
      Author-submitted freeware uploaded directly to the Info-Mac archive by
      Stephen Linhart (stephen@stephen.com).
    notes: >-
      Original BinHex-encoded StuffIt archive sumo-102.hqx (1,047,284 bytes,
      SHA-256
      3dd7caac34197fdc51555b62ab0b00a4dde0ce57f134b7e143112681ddf0e1af),
      containing SUMO™ 1.0.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sumo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8956
    license: Freeware (Free for personal use, author-submitted to Info-Mac)
    rights_holder: Stephen Linhart
    permission: >-
      Captured from the unchanged sumo-102.hqx archive running in Systemless.
---

![SUMO gameplay](incoming/sumo/screenshot.png)

**SUMO** is a 1998 classic Macintosh real-time action game by Stephen Linhart.
Control your marbled sumo sphere across a suspended circular arena, outmaneuver
an adaptive neural-network opponent, and push your rival off the edge to win
each round.
