---
id: macattack-199
kind: game
title: MacAttack 1.99
summary: >-
  1999 Classic Macintosh 3D Tempest-style arcade shooter by New Reality
  Software featuring full-screen rendered graphics, multiple difficulty levels,
  and fast-paced NetSpace virus-blasting action.
developer: New Reality Software
publisher: New Reality Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: MacAttack 1.99 ƒ/MacAttack 1.99
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 7c65a6ae8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged macattack-199.hqx archive
      on 68K (MacAttack 1.99 ƒ/MacAttack 1.99). Boots cleanly to the shareware
      dialog, enters the NetSpace briefing on clicking Play Demo, starts
      full-screen 800x600 3D gameplay via File -> New Game, and responds to
      mouse movement and firing, destroying enemies and advancing the score
      from 0 to 250 across 755 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8962
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/macattack-199.hqx
    expected_sha256: 2b496d559973687a3400b927b473efbcec6a01f4f17dabf7ece46d3be36a6f9e
    expected_size: 1612054
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/macattack-199.hqx
    - https://github.com/benletchford/systemless/issues/8962
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: New Reality Software
    permission: >-
      Author-submitted shareware release uploaded directly to the Info-Mac
      archive by New Reality Software (newreality@kagi.com) with a 3-level
      playable demo.
    notes: >-
      Original BinHex-encoded archive macattack-199.hqx (1,612,054 bytes,
      SHA-256 2b496d559973687a3400b927b473efbcec6a01f4f17dabf7ece46d3be36a6f9e),
      containing MacAttack 1.99.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macattack-199/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8962
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: New Reality Software
    permission: >-
      Captured from the unchanged macattack-199.hqx archive running in
      Systemless.
---

![MacAttack 1.99 gameplay](incoming/macattack-199/screenshot.png)

**MacAttack 1.99** is a 1999 Classic Macintosh 3D Tempest-style arcade shooter
by New Reality Software. Pilot your ship across the NetSpace web, blast
advancing viruses and mines with mouse-driven aiming and firing, and survive
across five difficulty settings in this 3-level shareware demo.
