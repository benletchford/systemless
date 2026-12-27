---
id: boogaloopers
kind: game
title: Boogaloopers 1.2
summary: >-
  Classic Macintosh PowerPC shareware arcade action game by Stick Man Games, Inc.
  where you patrol the Void with your mouse, looping around destructive Boogas
  while dodging Spaztix and Rat Bassards across unlimited sectors.
developer: Stick Man Games, Inc.
publisher: Stick Man Games, Inc.
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
aliases:
- /boogaloopers-12
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 16c2277fa
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Boogaloopers 1.2 BinHex/StuffIt
      archive (boogaloopers 1.2 ƒ/boogaloopers) on PowerPC. Dismisses the System
      Options dialog, renders the Stick Man Games splash and shareware Demo dialog, enters
      the title screen, clicks Start, selects Sector 1, and enters active 256-color Void
      gameplay with responsive mouse movement, spawning Boogas, and live HUD timer
      countdown across 1,125 frontend ticks (1,125 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7495
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f0bc42cb5
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Boogaloopers 1.2 BinHex archive
      on PowerPC (--prefer-powerpc) and headless Chromium browser pacing verification
      (60.04 host FPS, 60.04 guest ticks/s, 10.6 ms frame time, 0 rAF gaps > 50 ms, 0
      console errors). Dismisses the System Options dialog, advances past the Stick Man
      Games splash screen, clicks Demo on the shareware dialog, starts Sector 1, and
      enters live gameplay with player movement and Boogas spawning across 1,145 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8070
runtime:
  executable_path: boogaloopers 1.2 ƒ/boogaloopers
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc
    size_bytes: 2552088
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/boogalooper-12.hqx
    - https://github.com/benletchford/systemless/issues/7495
    - https://github.com/benletchford/systemless/issues/8070
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: 'Author-submitted shareware in the original Info-Mac distribution (boogalooper-12.hqx,
      From: info@smgames.com, Subject: boogaloopers v1.2).'
    notes: Original BinHex-encoded StuffIt archive containing the PowerPC Boogaloopers 1.2 application
      (2,552,088 bytes, SHA-256 bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc).
      Author-submitted shareware to the Info-Mac Archive (info@smgames.com). Bundled Read Me Section
      8 (Distribution Info) explicitly permits non-profit distribution without prior written notice
      provided the software is not modified in any way and is distributed in its entirety.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 46e044efbb56939e00e2a83d9f77b59e3693ae50e4c436e3891449bf34df2611
    size_bytes: 39749
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7495
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Boogaloopers 1.2
      Macintosh shareware application.
    notes: >-
      640-by-480 content-only gameplay capture of Boogaloopers 1.2 in Sector 1
      showing the 256-color Void playfield, player orb, spawning Boogas, and bottom status
      HUD with no Classic Mac menu bar, window title bar, or host UI.
- id: capture-boogaloopers-12
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b6dbfb83a6afa3838c9a8f98ed3750592ea8864c96ed1016ad5f9736c781b5b3
    size_bytes: 225667
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8070
    rights_holder: Stick Man Games, Inc.
    permission: Fresh Systemless capture from the freely redistributable Boogaloopers 1.2 distribution.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/boogalooper-12.hqx
- https://github.com/benletchford/systemless/issues/7495
---

![Boogaloopers 1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/46/46e044efbb56939e00e2a83d9f77b59e3693ae50e4c436e3891449bf34df2611.png)

Play **Boogaloopers 1.2** (1998), **Stick Man Games, Inc.'s** classic Macintosh
PowerPC shareware arcade action game. Patrol the Void between the matter and
anti-matter universes, loop around destructive Boogas to eliminate them, and
survive across unlimited sectors.

## Controls

- **Mouse** — Move your orb through the Void
- **Mouse Button** — Activate energy loop / interact with menus
- **Click `Demo` -> `start` -> `SECTOR 1`** — Begin a shareware demo game
