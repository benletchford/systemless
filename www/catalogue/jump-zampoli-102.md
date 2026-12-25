---
id: jump-zampoli-102
kind: game
title: "Jump Zampoli 1.02"
summary: >-
  PowerPC arcade action game by RampZamp where dwarves catapult each other off
  a seesaw to burst floating balloons across 8 playable demo levels.
developer: RampZamp
publisher: RampZamp
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 01e874ab2
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged jump-zampoli-102.hqx
      archive on PowerPC at 640x480 8-bit color. Boots through the Welcome
      controller setup dialog (Skip) and registration dialog (Register Later)
      to the main menu, launches into Level 1 in full-screen 256-color mode
      with animated dwarves on the seesaw catapult and floating balloons,
      completes the round through GAME OVER, and returns to the main menu
      across 515 frontend ticks (515 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9163
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/jump-zampoli-102.hqx
    expected_sha256: 37c66fd7889035bc8b1181ccba4b3297ab07b15873e9e57a8582f5915f994011
    expected_size: 7344330
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/jump-zampoli-102.hqx
    - https://github.com/benletchford/systemless/issues/9163
    license: Shareware Demo (Info-Mac)
    rights_holder: RampZamp
    permission: >-
      Classic Macintosh shareware demo (8 of 64 levels playable) submitted by
      the author to the Info-Mac Archive with intact archive redistribution
      permitted.
    notes: >-
      Original BinHex-encoded archive jump-zampoli-102.hqx (7,344,330 bytes,
      SHA-256 37c66fd7889035bc8b1181ccba4b3297ab07b15873e9e57a8582f5915f994011)
      containing the PowerPC Macintosh application Jump Zampoli.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/jump-zampoli-102/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9163
    license: Shareware Demo (Info-Mac)
    rights_holder: RampZamp
    permission: >-
      Captured from the unchanged jump-zampoli-102.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 640x480 screenshot of Jump Zampoli 1.02 running on PowerPC
      showing two dwarves on the seesaw catapult beneath floating balloons in
      Level 1.
---

**Jump Zampoli 1.02** is a PowerPC arcade action game by **RampZamp**,
distributed as a shareware demo (8 of 64 levels playable) via the Info-Mac
Archive.

Click **Skip** on the first-run controller dialog and **Register Later** on the
registration prompt, then click **NEW** to start Level 1 and catapult dwarves
into the air to burst floating balloons.

![Jump Zampoli 1.02](incoming/jump-zampoli-102/screenshot.png)
