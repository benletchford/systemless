---
id: digital-vendetta
kind: game
title: Digital Vendetta
summary: >-
  Classic 68K Macintosh two-player artillery arcade game by Mattias Sundström
  (Josefin Software), featuring a weapons shop, destructible mountain terrain,
  and adjustable cannon power and angle.
developer: Mattias Sundström
publisher: Josefin Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: e77b97744
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Digital Vendetta BinHex
      archive on classic 68K (--prefer-classic-68k). Readies Player 1 (Space)
      and Player 2 (Numpad 0) through the title screen and weapons shop into
      Round 1 on the 800x600 destructible mountain battlefield, holds W to raise
      Player 1 firing power from 0 to 10 (updating the HUD power bar and
      counter), and presses Space to fire a Baby Missile across 455 frontend
      ticks (1,055 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8149
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dig-ven.hqx
    expected_sha256: 9955caeea66dbca45e0e41a2f3fb5bcec44e2c0936844504dd3e3fcd2c879d95
    expected_size: 776586
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dig-ven.hqx
    - https://github.com/benletchford/systemless/issues/8149
    license: Freeware
    rights_holder: Mattias Sundström
    permission: >-
      Freely redistributable classic Macintosh game uploaded directly by the
      author (Mattias Sundström) to the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive dig-ven.hqx (776,586 bytes, SHA-256
      9955caeea66dbca45e0e41a2f3fb5bcec44e2c0936844504dd3e3fcd2c879d95)
      containing Digital Vendetta.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/digital-vendetta/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8149
    rights_holder: Mattias Sundström
    permission: >-
      Fresh Systemless capture from the freely redistributable Digital Vendetta
      Info-Mac distribution.
---

![Digital Vendetta gameplay](incoming/digital-vendetta/gameplay.png)

**Digital Vendetta** is a classic 68K Macintosh two-player artillery arcade
game by Mattias Sundström (Josefin Software).

Both players ready up on the title screen (Player 1: **Space**, Player 2:
**Numpad 0**), purchase munitions in the weapons shop—ranging from Baby
Missiles and Rollers to Heavy Nukes—and battle across randomly generated
mountain terrain by adjusting cannon angle and firing power.
