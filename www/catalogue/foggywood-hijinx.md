---
id: foggywood-hijinx
kind: game
title: "Foggywood Hijinx"
summary: >-
  Classic 1998 Macintosh TADS interactive fiction adventure by XYZZY
  Award-winning author Ivan Cockrum in which a prankster uncle's video will
  turns you and your relatives into chickens.
developer: "Ivan Cockrum"
publisher: "TextFeather, Inc."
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
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 5ac813854
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Foggywood Hijinx
      BinHex archive (Foggywood Hijinx) on PowerPC. Launches cleanly into
      MaxTADS 1.0.3 displaying the opening narrative and Front Lawn prompt,
      accepts keyboard command input (n + Return), and advances the story
      across 230 frontend ticks (230 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9293
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 5ac813854
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Foggywood Hijinx
      BinHex archive (Foggywood Hijinx) on classic 68K. Launches cleanly
      into MaxTADS 1.0.3, accepts keyboard command input (n + Return), and
      produces identical story output across 230 frontend ticks (830 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9293
runtime:
  executable_path: "Foggywood Hijinx"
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/foggywood-hijinx.hqx
    - https://github.com/benletchford/systemless/issues/9293
    license: Freeware
    rights_holder: "TextFeather, Inc."
    permission: >-
      Freely redistributable classic Macintosh freeware text adventure
      submitted directly by the author (Ivan Cockrum, ivan@cockrumville.com)
      to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Foggywood Hijinx (436,847 bytes,
      SHA-256 96d09f32254faac5ec64a3dfe81835ec658021967601356430f1a1899d972caa).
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
    - https://github.com/benletchford/systemless/issues/9293
    rights_holder: "TextFeather, Inc."
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Foggywood Hijinx classic Macintosh application.
    notes: >-
      Content-only 480x516 gameplay capture of Foggywood Hijinx on PowerPC
      showing the MaxTADS story window on the Front Lawn after entering the
      command "n", with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/foggywood-hijinx.hqx
- https://github.com/benletchford/systemless/issues/9293
---

![Foggywood Hijinx gameplay](incoming/foggywood-hijinx/screenshot.png)

Untangle a zany inheritance prank in **Foggywood Hijinx** (1998), a classic
Macintosh TADS interactive fiction adventure by XYZZY Award-winning writer
**Ivan Cockrum**. Gather at Foggywood Manor for the reading of Uncle Foggy's
video will—and figure out how to undo the effects of his ultimate invention
after it turns you and your relatives into chickens.

## Getting Started

- Type standard text-adventure commands at the `>` prompt (such as `look`,
  `n`, `examine`, or `about`) and press **Return**.
- Type `hint` at any time for built-in online hints.
