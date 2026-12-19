---
id: hoverspeeder
kind: game
title: HoverSpeeder 1.00(E)
summary: >-
  Classic PowerPC Macintosh perspective-2D jet-hover racing game by A. Takano
  (CoolBreezeSTUDIO), built on the M2GE v2 engine with animated courses, throttle
  control, and time-trial records.
developer: A. Takano (CoolBreezeSTUDIO)
publisher: CoolBreezeSTUDIO
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 1f2ebda99
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged hoverspeeder.hqx archive on
      PowerPC (--prefer-powerpc) at 800x600. Dismisses the QuickDraw speed advisory,
      advances through the M2GE v2 splash and HOVERSPEEDER title screen, starts Course 1
      (Yellow-Green Plain), accelerates to MAX power past the green starting light (TIME
      00:01:23), and steers right across the scrolling perspective-2D track across 2,010
      frontend ticks (2,010 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8351
runtime:
  executable_path: HoverSpeeder(E) folder/HoverSpeeder(FAT)
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a629a8910f5a5d0b4d2b35d26ed66e67b85258f3cd9e18d3676ce16717a4bb0e
    size_bytes: 1133937
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/hoverspeeder.hqx
    - https://github.com/benletchford/systemless/issues/8351
    license: Shareware
    rights_holder: A. Takano (CoolBreezeSTUDIO)
    permission: >-
      Author-submitted classic Macintosh shareware (US$10) distributed via the
      Info-Mac Archive by A. Takano (at-cbs@ca2.so-net.ne.jp).
    notes: >-
      Original BinHex-encoded archive hoverspeeder.hqx (1,133,937 bytes, SHA-256
      a629a8910f5a5d0b4d2b35d26ed66e67b85258f3cd9e18d3676ce16717a4bb0e) containing
      HoverSpeeder(E) folder/HoverSpeeder(FAT) and its course/graphics data.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d26f3aea90e6422cf085d76866aa662a6cf2a7fe2caa09aba4feaef0a2661b1e
    size_bytes: 9016
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8351
    license: Shareware
    rights_holder: A. Takano (CoolBreezeSTUDIO)
    permission: >-
      Fresh Systemless capture from the freely redistributable HoverSpeeder 1.00(E)
      Info-Mac shareware distribution.
    notes: >-
      PowerPC 320x176 content-only gameplay capture of HoverSpeeder 1.00(E) on Course
      1 (Yellow-Green Plain) accelerating at MAX power and steering right past the
      starting gate.
---

![HoverSpeeder 1.00(E) gameplay](https://assets.systemless.org/catalogue/media/sha256/d2/d26f3aea90e6422cf085d76866aa662a6cf2a7fe2caa09aba4feaef0a2661b1e.png)

**HoverSpeeder 1.00(E)** is a classic Macintosh perspective-2D jet-hover racing
game by **A. Takano (CoolBreezeSTUDIO)**, built on the M2GE v2 engine. Race
across scrolling courses against regulation and record times on a jet-powered
hoverbike.

Click **OK** on the startup advisory, press **Z** or **X** to start from the
title screen, hold **Z** to accelerate, and use the **Left** and **Right** arrow
keys to steer.
