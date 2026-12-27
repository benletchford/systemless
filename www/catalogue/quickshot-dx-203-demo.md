---
id: quickshot-dx-203-demo
kind: game
title: "QuickShot Deluxe 2.03 Demo"
summary: >-
  Police-style firearms training and light-gun arcade simulation by Jim
  Plamondon featuring digitized live-action targets, threat assessment,
  breakable scenery, and post-level shot replay.
developer: Jim Plamondon
publisher: Jim Plamondon
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
aliases:
- /quickshot-deluxe-2-demo
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 29a7b07e1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged quickshot-dx-203.hqx
      archive on PowerPC at 800x600. Boots cleanly through the splash screen
      to the QuickShot Deluxe 2.0 title screen, opens Standard mode from the
      Game menu, accepts Level 1 in the briefing dialog, and runs live
      digitized-video target gameplay with mouse-aimed pistol tracking,
      shooting, ammo decrement, and enemy fire across 817 frontend ticks
      (776 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9229
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 80cb20960
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged quickshot-dx-203.hqx
      archive on PowerPC. Launches cleanly to the intro and QuickShot Deluxe
      2.0 title screen, starts a Standard game via the Game menu, advances
      past the level briefing via Continue into the driveway stage, renders
      digitized-video targets (both innocent bystanders and armed assailants),
      and registers mouse-aimed shots (leaving bullet holes and decrementing
      the ammo counter) across 595 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8933
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/quickshot-dx-203.hqx
    expected_sha256: f208cb08d0c246d9619ccd3ff761917051ead4bb30f45b0980fd00a7ff0d56d9
    expected_size: 7314876
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/quickshot-dx-203.hqx
    - https://github.com/benletchford/systemless/issues/9229
    - https://github.com/benletchford/systemless/issues/8933
    license: Demo (Jim Plamondon / Info-Mac)
    rights_holder: Jim Plamondon
    permission: 'Author-submitted classic Macintosh demo (From: QSDX@aol.com, Jim Plamondon) distributed
      via the Info-Mac Archive with non-commercial redistribution permitted.'
    notes: Original BinHex-encoded archive quickshot-dx-203.hqx (7,314,876 bytes, SHA-256 f208cb08d0c246d9619ccd3ff761917051ead4bb30f45b0980fd00a7ff0d56d9)
      containing the PowerPC Macintosh application QuickShot Deluxe 2.03 Demo.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/quickshot-dx-203-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9229
    license: Demo (Jim Plamondon / Info-Mac)
    rights_holder: Jim Plamondon
    permission: >-
      Captured from the unchanged quickshot-dx-203.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x580 gameplay screenshot of QuickShot Deluxe 2.03 Demo
      on Level 1 showing an armed target emerging from behind the convertible
      in the driveway with the live ammo counter, lives HUD, and mouse-aimed
      pistol.
- id: capture-quickshot-deluxe-2-demo
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/quickshot-dx-203-demo/quickshot-deluxe-2-demo.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8933
    license: Shareware demo (author-submitted to Info-Mac)
    rights_holder: Jim Plamondon
    permission: Captured from the unchanged quickshot-dx-203.hqx archive running in Systemless.
---

**QuickShot Deluxe 2.03 Demo** is a PowerPC police-style firearms training and
light-gun arcade simulation by **Jim Plamondon**, submitted to the Info-Mac
Archive in 1999.

Digitized live-action suspects and innocent bystanders pop out from behind
cover across suburban and urban scenes. You must assess each threat before
firing, aim with the mouse, conserve ammunition, and avoid injuring innocents,
with breakable scenery and a post-level shot replay.

![QuickShot Deluxe 2.03 Demo gameplay](incoming/quickshot-dx-203-demo/screenshot.png)
