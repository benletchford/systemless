---
id: foggywood-hijinx
kind: game
title: Foggywood Hijinx
summary: >-
  1998 classic Macintosh 68K and PowerPC text adventure by Ivan Cockrum
  (TextFeather, Inc.) built with MaxTADS, where a reading of Uncle Foggy's
  video will turns you and your relatives into chickens.
developer: Ivan Cockrum (TextFeather, Inc.)
publisher: TextFeather, Inc.
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 3c2d17149
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged foggywood-hijinx.hqx
      archive on PowerPC (Foggywood Hijinx, MaxTADS 1.0.3). Verifies booting
      directly into the Front Lawn opening narrative and command prompt,
      accepting typed commands (about, n, i), scrolling output smoothly, and
      advancing the story state when Mr. Dorkings opens the front door, with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8846
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 3c2d17149
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged foggywood-hijinx.hqx
      archive on 68K (Foggywood Hijinx, MaxTADS 1.0.3). Verifies booting
      directly into the Front Lawn opening narrative and command prompt,
      accepting typed commands (about, n, i), scrolling output smoothly, and
      advancing the story state when Mr. Dorkings opens the front door, with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8846
runtime:
  executable_path: Foggywood Hijinx
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/foggywood-hijinx.hqx
    expected_sha256: 96d09f32254faac5ec64a3dfe81835ec658021967601356430f1a1899d972caa
    expected_size: 436847
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/foggywood-hijinx.hqx
    - https://github.com/benletchford/systemless/issues/8846
    license: Freeware (freely redistributable)
    rights_holder: Ivan Cockrum (TextFeather, Inc.)
    permission: >-
      Submitted directly by the author Ivan Cockrum (ivan@cockrumville.com) to
      the Info-Mac archive as freely redistributable freeware (created for Adam
      Cadre's Chicken Comp and Lucian Smith's Mini-Comp).
    notes: >-
      Original BinHex archive foggywood-hijinx.hqx (436,847 bytes, SHA-256
      96d09f32254faac5ec64a3dfe81835ec658021967601356430f1a1899d972caa).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/foggywood-hijinx/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8846
    license: Freeware (freely redistributable)
    rights_holder: Ivan Cockrum (TextFeather, Inc.)
    permission: >-
      Captured from the unchanged foggywood-hijinx.hqx archive running in
      Systemless.
---

![Foggywood Hijinx gameplay](incoming/foggywood-hijinx/screenshot.png)

**Foggywood Hijinx** (Release 2) is a 1998 classic Macintosh fat-binary (68K
and PowerPC) interactive fiction text adventure by XYZZY Award-winning writer
Ivan Cockrum (TextFeather, Inc.), packaged with the MaxTADS 1.0.3 runtime.
