---
id: boogaloopers-12
kind: game
title: Boogaloopers 1.2
summary: >-
  Fast-paced PowerPC Macintosh arcade game by Stick Man Games where you steer a
  ship with the mouse to encircle and destroy destructive Boogas in the Void
  while dodging Spaztix and Rat Bassards.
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f0bc42cb5
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Boogaloopers 1.2 BinHex
      archive on PowerPC (--prefer-powerpc) and headless Chromium browser
      pacing verification (60.04 host FPS, 60.04 guest ticks/s, 10.6 ms frame
      time, 0 rAF gaps > 50 ms, 0 console errors). Dismisses the System Options
      dialog, advances past the Stick Man Games splash screen, clicks Demo on
      the shareware dialog, starts Sector 1, and enters live gameplay with
      player movement and Boogas spawning across 1,145 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8070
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
    - https://github.com/benletchford/systemless/issues/8070
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Author-submitted shareware to the Info-Mac Archive (info@smgames.com).
      Bundled Read Me Section 8 (Distribution Info) explicitly permits
      non-profit distribution without prior written notice provided the software
      is not modified in any way and is distributed in its entirety.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC
      boogaloopers 1.2 application, data files, Order Form, and Read Me
      (2,552,088 bytes, SHA-256
      bcbf725cabaa808c5636acb1988c5fe41a5d6d802640bd0d5ee0008d42ba75bc).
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
    - https://github.com/benletchford/systemless/issues/8070
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Boogaloopers 1.2
      distribution.
---

**Boogaloopers 1.2** is a fast-paced 1998 PowerPC Macintosh arcade game by Stick
Man Games, Inc. Guide your ship with the mouse through the Void, looping your
energy tail around clusters of Boogas and enemies to collapse them in a spatial
well without breaking your tether or colliding with hazards.

Click **OK** on the System Options dialog, click **Demo** on the shareware
prompt, then choose **start** and select a starting sector to play.
