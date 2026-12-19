---
id: skydive-10
kind: game
title: Skydive 1.0
summary: >-
  Classic Macintosh freeware arcade skydiving shooter by Joe Flores (PURGE)
  where you dodge and shoot enemy skydivers and fighter jets during a high-altitude
  freefall.
developer: Joe Flores (PURGE)
publisher: Joe Flores (PURGE)
year: 1999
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
    systemless_version: d6cbb0789
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sky-dive-10.hqx archive on
      Classic 68K at 800x600. Boots to the Skydive v1.0 title window, starts active
      gameplay via File -> New Game, verifies enemy skydivers, fighter jets,
      starfield, altitude bar, health/ammo HUD, sound effects, and mouse-controlled
      movement and firing across 345 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8438
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
    expected_sha256: 40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6
    expected_size: 199435
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
    - https://github.com/benletchford/systemless/issues/8438
    license: Freeware
    rights_holder: Joe Flores
    permission: >-
      Classic Macintosh freeware arcade game submitted directly by author Joe
      Flores (jflores@mines.edu) to the public Info-Mac archive for free
      redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive sky-dive-10.hqx (199,435 bytes,
      SHA-256 40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/skydive-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8438
    license: Freeware
    rights_holder: Joe Flores
    permission: Captured from the unchanged sky-dive-10.hqx archive running in Systemless.
---

![Skydive 1.0 gameplay](incoming/skydive-10/screenshot.png)

**Skydive 1.0** is a classic Macintosh freeware arcade shooter created by Joe
Flores (PURGE). Guide your skydiver through a high-altitude freefall, steering
with the mouse to dodge incoming fighter jets and enemy skydivers while firing
back and watching your health, ammo, and altitude gauge.
