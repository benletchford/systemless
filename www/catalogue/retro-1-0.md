---
id: retro-1-0
kind: game
title: "Retro 1.0"
summary: >-
  Fast-paced PowerPC classic Macintosh arcade shooter by Zack Morris / Z Sculpt
  Entertainment featuring parallax scrolling, randomized alien worlds, and
  two-player simultaneous play.
developer: Zack Morris / Z Sculpt Entertainment
publisher: Z Sculpt Entertainment
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: d23388317
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged retro-10.hqx archive on
      PowerPC at 640x480. Boots through the Z Sculpt splash, Retro title screen,
      and instructions overlay, dismisses the shareware dialog via Not Yet,
      launches into a randomized level via PLAY, and responds to Up Arrow and
      Space movement and weapon firing across 1,010 frontend ticks (1,010 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9137
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/retro-10.hqx
    expected_sha256: b740e6951fec87a51999306ed7f787bd27fc06129b6ec1858e9594e918f3d241
    expected_size: 6202884
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/retro-10.hqx
    - https://github.com/benletchford/systemless/issues/9137
    license: Shareware (Info-Mac)
    rights_holder: Zack Morris / Z Sculpt Entertainment
    permission: >-
      Classic Macintosh shareware distributed via the Info-Mac Archive with
      intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive retro-10.hqx (6,202,884 bytes, SHA-256
      b740e6951fec87a51999306ed7f787bd27fc06129b6ec1858e9594e918f3d241)
      containing the PowerPC Macintosh application Retro 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/retro-1-0/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9137
    license: Shareware (Info-Mac)
    rights_holder: Zack Morris / Z Sculpt Entertainment
    permission: >-
      Captured from the unchanged retro-10.hqx archive running in Systemless
      on PowerPC.
    notes: >-
      Content-only 640x480 screenshot of Retro 1.0 running on PowerPC showing
      the main menu, spacecraft, and alien canyon backdrop.
---

**Retro 1.0** is a PowerPC classic Macintosh arcade shooter by **Zack Morris**
(**Z Sculpt Entertainment**), distributed via the Info-Mac Archive.

Click through the splash and title screens, dismiss the instructions and
shareware reminder (**Not Yet**), and click **PLAY** to launch into randomized
alien worlds with parallax scrolling, stereo sound, and optional two-player
play.

![Retro 1.0](incoming/retro-1-0/screenshot.png)
