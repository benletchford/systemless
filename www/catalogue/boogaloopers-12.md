---
id: boogaloopers-12
kind: game
title: Boogaloopers 1.2
summary: >-
  Fast-paced PowerPC Macintosh 256-color arcade action game set in the Void
  between the matter and anti-matter universes, where you pilot your ship with
  the mouse to eliminate destructive Boogas while dodging Spaztix and Rat Bassards.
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
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 97e5ee638
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged boogalooper-12.hqx archive on
      PowerPC at 800x600. Boots cleanly through the System Options dialog, Stick Man
      Games splash screen, shareware Demo dialog, main menu, and starting sector
      selector into Sector 21 gameplay with responsive mouse movement and firing
      across 820 frontend ticks (820 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8387
runtime:
  executable_path: boogaloopers 1.2 ƒ/boogaloopers
  screen_size:
  - 800
  - 600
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
    - https://github.com/benletchford/systemless/issues/8387
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: "Author-submitted classic Macintosh shareware (From: info@smgames.com, Copyright © 1997-98 Stick Man Games, Inc.) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive boogalooper-12.hqx (2,552,088 bytes,
      SHA-256 bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc)
      containing Boogaloopers 1.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/boogaloopers-12/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8387
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Boogaloopers 1.2
      Info-Mac distribution.
    notes: >-
      PowerPC 640x480 content-only gameplay capture of Boogaloopers 1.2 showing
      Sector 21 action with the player ship, 3D-rendered Boogas and Void enemies,
      and the bottom status HUD.
---

![Boogaloopers 1.2 gameplay](incoming/boogaloopers-12/gameplay.png)

**Boogaloopers 1.2** (1998) is a classic PowerPC Macintosh arcade action game by
**Stick Man Games, Inc.**

Set in the Void between the matter and anti-matter universes, Boogaloopers puts
you in control of a cosmic janitor ship tasked with eliminating balls of energy
called Boogas before they collapse the Void, while contending with 11 different
denizens including Spaztix and Rat Bassards across unlimited sectors.
