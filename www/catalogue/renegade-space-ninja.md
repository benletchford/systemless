---
id: renegade-space-ninja
kind: game
title: Renegade Space Ninja 1.0
summary: >-
  Classic Macintosh 2D fighting game in the spirit of Street Fighter II by
  John Stiles, featuring six fighters, punch/kick/throw combat, and mystic
  energy blasts.
developer: John Stiles
publisher: John Stiles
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
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: b10458a21
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged renegade-space-ninja-10.hqx
      archive on PowerPC at 640x480. Boots cleanly through the intro story and
      animated title screen, enters 1 Player character select, selects a fighter,
      and runs live 1v1 fighting gameplay with movement and mystic energy blast
      attacks across 530 frontend ticks (530 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8391
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: b10458a21
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged renegade-space-ninja-10.hqx
      archive on Classic 68K at 640x480. Boots cleanly through the intro story
      and animated title screen, enters 1 Player character select, selects a
      fighter, and runs live 1v1 fighting gameplay with movement and fiery
      energy projectile attacks across 530 frontend ticks (1,130 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8391
runtime:
  executable_path: RSN 1.0/RSN
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/renegade-space-ninja-10.hqx
    expected_sha256: e68d74dc67aae8cbba6f468c774585c6654e5b4661d5b3bcec37b5b1b4ff5b6e
    expected_size: 1976871
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/renegade-space-ninja-10.hqx
    - https://github.com/benletchford/systemless/issues/8391
    license: Freeware
    rights_holder: John Stiles
    permission: >-
      Author-submitted classic Macintosh game (From: John Stiles,
      jstiles@cello.gina.calstate.edu) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded StuffIt archive renegade-space-ninja-10.hqx
      (1,976,871 bytes, SHA-256
      e68d74dc67aae8cbba6f468c774585c6654e5b4661d5b3bcec37b5b1b4ff5b6e)
      containing the fat PowerPC/68K application RSN 1.0/RSN.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/renegade-space-ninja/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8391
    license: Freeware
    rights_holder: John Stiles
    permission: >-
      Fresh Systemless capture from the freely redistributable Renegade Space
      Ninja 1.0 Info-Mac distribution.
    notes: >-
      PowerPC 640x480 content-only gameplay capture of Renegade Space Ninja 1.0
      showing live 1v1 combat with health bars and a mystic energy attack.
---

![Renegade Space Ninja gameplay](incoming/renegade-space-ninja/gameplay.png)

**Renegade Space Ninja 1.0** is a classic 2D fighting game for PowerPC and 68K
Macintosh by **John Stiles**, inspired by *Street Fighter II*.

Choose from six fighters in 1-player or 2-player matches and battle using
punches, kicks, throws, and mystic energy blasts across 256-color arenas.
