---
id: ophiuchus-100
kind: game
title: Ophiuchus 1.0.0
summary: >-
  Classic Macintosh PowerPC side-scrolling lunar canyon action shooter by Adam
  Winiecki (Judah Software), featuring mission maps, upgrades, and special weapons.
developer: Adam Winiecki (Judah Software)
publisher: Judah Software
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 5dfbb5691
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Ophiuchus 1.0.0 BinHex archive
      on PowerPC (--prefer-powerpc). Boots cleanly in 256-colour mode to the title
      screen, advances through PLAY and the story intro to the lunar mission map, launches
      Fly Mission, and thrusts the ship off the launch pad into active lunar canyon
      flight across 505 frontend ticks (505 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8122
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 448253e510b04b9bdf7b38157c07775c6b82fee2ba14e8cb3d66a0405e40fdcb
    size_bytes: 3086424
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ophiuchus-100.hqx
    - https://github.com/benletchford/systemless/issues/8122
    license: Shareware
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Freely redistributable shareware submitted directly to the Info-Mac Archive by
      Adam Winiecki (winiecki@pacifier.com / adamw@kagi.com).
    notes: >-
      Original BinHex-encoded archive ophiuchus-100.hqx (3,086,424 bytes, SHA-256
      448253e510b04b9bdf7b38157c07775c6b82fee2ba14e8cb3d66a0405e40fdcb) containing
      Ophiuchus 1.0.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 75bd5777bc8f20bd0de185d4a9306885d0cae971612180645cda893d4444938b
    size_bytes: 85840
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8122
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Ophiuchus 1.0.0
      distribution.
---

![Ophiuchus 1.0.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/75/75bd5777bc8f20bd0de185d4a9306885d0cae971612180645cda893d4444938b.png)

**Ophiuchus 1.0.0** is a classic Macintosh side-scrolling lunar canyon action
shooter by Adam Winiecki (Judah Software, 1999).

Navigate perilous lunar canyons, battle enemy bases and guided missiles, and
equip special weapons and gadgets such as decoys and cloaking devices from the
Supply Store. Steer with the mouse, thrust with **Space** or the mouse button,
fire bullets with **Command**, launch missiles with **Option**, and trigger
afterburners with **Shift**.
