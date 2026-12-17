---
id: sentinels-of-ceth-15
kind: game
title: Sentinels of Ceth 1.5
summary: >-
  Fast-paced PowerPC Macintosh arcade blaster by Stick Man Games where you
  defend the 12 Gems of Ceth against waves of Doltres ships and spend blessings
  at the Temple Gift Shop on weapon and ship upgrades.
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
    systemless_version: b7e3991b9
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Sentinels of Ceth 1.5
      BinHex archive on PowerPC (--prefer-powerpc) and headless Chromium browser
      pacing verification (59.98 host FPS, 59.98 guest ticks/s, 2.2 ms steady
      frame time, 0 rAF gaps > 50 ms, 0 console errors). Dismisses the System
      Options dialog, advances past the Stick Man Games splash screen, clicks
      Demo on the shareware dialog, starts Wave 1, and enters live combat
      defending the 12 Gems of Ceth against Doltres ships across 1,056 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8072
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sentinels-of-ceth-15.hqx
    expected_sha256: 2605b83ff342f0a1170442c3b3dbb193315117df43be9f8917869338b9eae3e4
    expected_size: 5029265
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sentinels-of-ceth-15.hqx
    - https://github.com/benletchford/systemless/issues/8072
    license: Shareware
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Author-submitted shareware to the Info-Mac Archive (info@smgames.com).
      Stick Man Games, Inc. distributes the complete, unmodified package as
      freely redistributable shareware with a 5-minute Demo mode.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC Sentinels
      of Ceth 1.5 application, data files, and documentation (5,029,265 bytes,
      SHA-256 2605b83ff342f0a1170442c3b3dbb193315117df43be9f8917869338b9eae3e4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sentinels-of-ceth-15/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8072
    rights_holder: Stick Man Games, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Sentinels of Ceth
      1.5 distribution.
---

**Sentinels of Ceth 1.5** is a fast-paced 1998 PowerPC Macintosh arcade blaster
by Stick Man Games, Inc. Defend the 12 Gems of Ceth at the center of the temple
against waves of incoming Doltres ships, earning blessings from the Goddess Ceth
to purchase guided missiles, energy mines, and engine upgrades at the Temple
Gift Shop.

Click **OK** on the System Options dialog, click **Demo** on the shareware
prompt, then choose **START** and select a starting wave to play.
