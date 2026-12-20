---
id: wrath-of-the-aliens
kind: game
title: Wrath of the Aliens
summary: >-
  Classic Macintosh 68K arcade space shooter by Mailys Jans where you battle the
  Alien StarBase in full-screen 256-color action.
developer: Mailys Jans
publisher: Mailys Jans
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 24ec957c2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged wrath-of-the-aliens.hqx archive
      on 68K (Wrath of the Aliens/Wrath of the Aliens). Verifies 256-color title
      screen rendering, clicking to start gameplay, live Alien StarBase movement, HUD
      counters (Starbase Damage and Lives), and player input across 355 frontend ticks (955
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8460
runtime:
  executable_path: Wrath of the Aliens/Wrath of the Aliens
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 99a808647ae4faf9192f6a8fb85281581cb8ee29a9ecc880c0ed89d4b08bea22
    size_bytes: 462681
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/wrath-of-the-aliens.hqx
    - https://github.com/benletchford/systemless/issues/8460
    license: Freeware
    rights_holder: Mailys Jans
    permission: >-
      Original freeware game submitted directly by the author (Mailys Jans) to the
      public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex archive wrath-of-the-aliens.hqx (462,681 bytes, SHA-256
      99a808647ae4faf9192f6a8fb85281581cb8ee29a9ecc880c0ed89d4b08bea22) containing Wrath of
      the Aliens/Wrath of the Aliens and its companion graphics, sound, and data files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e8ac17a1df0a1af5967af30a6256490b6d2df95c9682063334c0f32db192446c
    size_bytes: 24014
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8460
    license: Freeware
    rights_holder: Mailys Jans
    permission: >-
      Captured from the unchanged wrath-of-the-aliens.hqx archive running in
      Systemless.
---

![Wrath of the Aliens gameplay](https://assets.systemless.org/catalogue/media/sha256/e8/e8ac17a1df0a1af5967af30a6256490b6d2df95c9682063334c0f32db192446c.png)

**Wrath of the Aliens** is a classic Macintosh arcade space shooter by Mailys
Jans. Launch into full-screen 256-color space and destroy the roving Alien
StarBase while managing your remaining lives.
