---
id: boogaloopers-12
kind: game
title: Boogaloopers 1.2
summary: >-
  Classic 1998 PowerPC Macintosh top-down space arcade shooter by Stick Man
  Games, Inc. where you pilot your craft across 50+ sectors, dodging hazards,
  linked satellites, and waves of alien foes while upgrading your weapons and
  shields.
developer: Stick Man Games, Inc.
publisher: Stick Man Games, Inc.
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 97a4fa7f7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Boogaloopers 1.2 BinHex
      archive (boogaloopers 1.2 ƒ/boogaloopers) on PowerPC. Dismisses the
      System Options dialog and Stick Man Games splash screen, enters Demo mode
      from the shareware dialog, starts a game from the title screen, selects
      Sector 21, and moves and fires in active arcade gameplay across 1,360
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8714
runtime:
  executable_path: boogaloopers 1.2 ƒ/boogaloopers
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/boogalooper-12.hqx
    expected_sha256: bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc
    expected_size: 2552088
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/boogalooper-12.hqx
    - https://github.com/benletchford/systemless/issues/8714
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Freely redistributable classic Macintosh PowerPC shareware game
      (10-minute Demo mode) by Stick Man Games, Inc., submitted to the
      Info-Mac archives (/info-mac/game/arc/) on 4 May 1998.
    notes: >-
      Original BinHex archive containing boogaloopers 1.2 ƒ/boogaloopers
      (2,552,088 bytes, SHA-256
      bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/boogaloopers-12/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8714
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Boogaloopers 1.2 classic Macintosh application.
    notes: >-
      Content-only 640x480 gameplay capture of Boogaloopers 1.2 on PowerPC
      showing active Sector 21 space combat with enemies, linked satellites,
      asteroids, and the bottom HUD, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/boogalooper-12.hqx
- https://github.com/benletchford/systemless/issues/8714
---

![Boogaloopers 1.2 gameplay](incoming/boogaloopers-12/screenshot.png)

Pilot your craft through waves of alien foes, mines, and linked satellites in
**Boogaloopers 1.2** (1998), **Stick Man Games, Inc.**'s classic PowerPC
Macintosh top-down arcade shooter. Choose your starting sector and survive
fast-paced space combat while collecting power-ups to upgrade your weapons and
shields.

## Getting Started

- Press **Return** (or click **OK**) on the startup System Options dialog, then
  click to skip the Stick Man Games splash screen.
- Click **Demo** in the shareware registration dialog to play the built-in
  10-minute demo, then click **start** on the title screen.
- Click a starting sector (Sector 1, 11, 21, or 41) to jump straight into
  action. Move the mouse to steer your craft and click to fire.
