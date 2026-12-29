---
id: bob-vs-the-aliens
kind: game
title: "Bob vs The Aliens! 1.21"
summary: >-
  1997 classic Macintosh 68K shareware side-scrolling action platformer by Laurie
  Murphy (Foxchange Productions) where secret agent Bob infiltrates an
  underground alien base armed with an energy gun.
developer: "Laurie Murphy"
publisher: "Foxchange Productions"
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 326bbf52b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bob 1.2.1 BinHex archive
      (Bob 1.2.1/Bob vs The Aliens) on Classic 68K at 800x600. Boots cleanly to
      the Foxchange Productions splash dialog, advances past Continue and the
      timed shareware registration prompt (Not Yet) to the Bob Vs The Aliens
      launcher window, starts gameplay via Play into the 640x480 side-scrolling
      level, plays the Transport sound, and scrolls the level right in response
      to Right Arrow input across 882 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9437
runtime:
  executable_path: "Bob 1.2.1/Bob vs The Aliens"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/bob-121.hqx
    expected_sha256: 67975707baedf0e3026b5c3689969c3f2a62f59bc54ca56507d55eb70b6d0d4e
    expected_size: 714050
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/bob-121.hqx
    - https://github.com/benletchford/systemless/issues/9437
    license: Shareware
    rights_holder: "Laurie Murphy"
    permission: >-
      Author-submitted classic Macintosh shareware uploaded directly by Laurie
      Murphy (rmurphy@ruralnet.net.au) to the Info-Mac Archive (/info-mac/game/)
      for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive bob-121.hqx (714,050 bytes,
      SHA-256 67975707baedf0e3026b5c3689969c3f2a62f59bc54ca56507d55eb70b6d0d4e)
      containing Bob vs The Aliens! 1.21 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bob-vs-the-aliens/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9437
    license: Shareware
    rights_holder: "Laurie Murphy"
    permission: >-
      Fresh Systemless capture from the unchanged Bob vs The Aliens! 1.21
      Info-Mac shareware distribution.
    notes: >-
      640x480 content-only Classic 68K gameplay capture showing secret agent Bob
      advancing across the first underground alien base level.
---

![Bob vs The Aliens! 1.21 gameplay](incoming/bob-vs-the-aliens/screenshot.png)

**Bob vs The Aliens! 1.21** is a 1997 Classic Macintosh 68K side-scrolling
action platformer by Laurie Murphy (Foxchange Productions).

Take control of secret agent Bob, infiltrate the underground alien base with
your energy gun and suit, and battle aliens and monsters across scrolling
levels.
