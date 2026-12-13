---
id: eagle-strike
kind: game
title: Eagle Strike 1.03
summary: >-
  Classic Macintosh PowerPC shareware top-down arcade shoot-em-up by Jim
  Plamondon where you pilot an F-15 over scrolling terrain against waves of Soviet
  fighters, bombers, and helicopters with power upgrades and screen-clearing nukes.
developer: Jim Plamondon
publisher: Jim Plamondon
year: 1997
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
    systemless_version: b31a6d406
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Eagle Strike 1.03
      BinHex/StuffIt archive (Eagle Strike ƒ/Eagle Strike v1.03) on PowerPC. Dismisses the
      unregistered shareware dialog via Play Unregistered Version into the Eagle Strike splash
      screen, starts a new game via File -> New Game, renders the scrolling terrain,
      F-15 fighter, Soviet enemy formation, green powerup, lives, nukes, and score HUD,
      and responds to mouse steering and Spacebar missile fire, destroying a Soviet
      fighter and incrementing the score from 0 to 100 across 348 frontend ticks (322 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7469
runtime:
  executable_path: Eagle Strike ƒ/Eagle Strike v1.03
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e7664da67ce9bf5f6dc111790433560152891ca5dfb5f5264e0e7f0c231fdeca
    size_bytes: 4067227
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/eagle-strike-103.hqx
    - https://github.com/benletchford/systemless/issues/7469
    license: Shareware
    rights_holder: Jim Plamondon
    permission: "Author-submitted shareware in the original Info-Mac distribution (eagle-strike-103.hqx, From: JimPlan@aol.com, Subject: eagle_strike_v1.03.sit.hqx)."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC-native Eagle
      Strike 1.03 application (4,067,227 bytes, SHA-256
      e7664da67ce9bf5f6dc111790433560152891ca5dfb5f5264e0e7f0c231fdeca).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8de772df24a85536e0ccf346d7a75aebd5d9aef56eb1f148f262395c2c7f022f
    size_bytes: 58996
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7469
    rights_holder: Jim Plamondon
    permission: >-
      Fresh Systemless capture from the freely redistributable Eagle Strike 1.03
      Macintosh shareware application.
    notes: >-
      638-by-458 content-only PowerPC gameplay capture showing the F-15 firing
      missiles at a formation of Soviet fighters over scrolling terrain with a green powerup,
      6 lives, 6 nukes, and Score 100, excluding the Classic Mac menu bar, window
      chrome, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/eagle-strike-103.hqx
- https://github.com/benletchford/systemless/issues/7469
---

![Eagle Strike 1.03 gameplay](https://assets.systemless.org/catalogue/media/sha256/8d/8de772df24a85536e0ccf346d7a75aebd5d9aef56eb1f148f262395c2c7f022f.png)

Play **Eagle Strike 1.03** (1997), **Jim Plamondon's** classic Macintosh PowerPC
shareware top-down arcade shoot-em-up. Pilot your F-15 over scrolling terrain as
Soviet fighters, bombers, and helicopters attack from all sides, dodging enemy
fire while launching missiles, collecting power upgrades, and deploying nukes to
clear the skies. The unregistered shareware edition includes two playable levels.

## Controls

- **Mouse** — Steer F-15
- **`Space`** — Fire missiles
- **`File -> New Game` (`Cmd+N`)** — Start a new game
