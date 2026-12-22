---
id: ns-tower-25
kind: game
title: NS-TOWER 2.5
summary: >-
  Classic 68K Macintosh 256-color vertical tower-climbing arcade game by
  Akihiko Kusanagi (NAGI-P SOFT) where you charge jumps and leap upward across
  moving platforms and springboards to climb as many floors as possible.
developer: Akihiko Kusanagi
publisher: NAGI-P SOFT
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 4ecd64711
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged NS-TOWER 2.5 BinHex
      archive (NS-TOWER 2.5/NS-TOWER) on 68K. Dismisses the shareware notice
      dialog, clicks New Game, and verifies active tower-climbing gameplay with
      character movement (Right arrow), jump power charging and jumping
      (Space), springboard landing, and POWER/floor/difficulty HUD across 355
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8729
runtime:
  executable_path: NS-TOWER 2.5/NS-TOWER
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
    expected_sha256: ac92f79a4d472b886a0a3333df5483bf2135c3e73c0b657f84a7e358c75d1566
    expected_size: 817562
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
    - https://github.com/benletchford/systemless/issues/8729
    license: Shareware
    rights_holder: Akihiko Kusanagi (NAGI-P SOFT)
    permission: >-
      Freely redistributable classic Macintosh shareware game by Akihiko
      Kusanagi (NAGI-P SOFT), submitted to the Info-Mac archives
      (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing NS-TOWER 2.5/NS-TOWER (817,562 bytes,
      SHA-256
      ac92f79a4d472b886a0a3333df5483bf2135c3e73c0b657f84a7e358c75d1566).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ns-tower-25/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8729
    rights_holder: Akihiko Kusanagi (NAGI-P SOFT)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      NS-TOWER 2.5 classic Macintosh application.
    notes: >-
      Content-only gameplay capture of NS-TOWER 2.5 on 68K showing active
      mid-jump tower-climbing gameplay with charged POWER gauge, floor counter
      (0001F), moving platforms, springboards, and difficulty/record HUD, with
      no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
- https://github.com/benletchford/systemless/issues/8729
---

![NS-TOWER 2.5 gameplay](incoming/ns-tower-25/screenshot.png)

Climb as high as you can in **NS-TOWER 2.5**, **Akihiko Kusanagi**'s classic
256-color 68K Macintosh vertical platforming arcade game from **NAGI-P SOFT**.
Charge your jump gauge, time your leaps onto rising brick platforms and
springboards, and chase a new floor record before the tower scrolls you off the
bottom.

## Getting Started

- Click **OK** on the shareware notice dialog, then click **New Game** (or
  **Practice**) to start climbing.
- Move left and right with the **Left** and **Right** arrow keys.
- Hold **Space** to charge your jump power and release to leap upward onto
  higher platforms.
