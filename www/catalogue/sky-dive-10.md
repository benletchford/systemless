---
id: sky-dive-10
kind: game
title: SkyDive 1.0
summary: >-
  Classic 68K Macintosh arcade shooter by Joe Flores (PURGE) where you skydive
  through waves of enemy divers and fighter jets, steering with the mouse and
  firing to survive the descent.
developer: Joe Flores
publisher: PURGE
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 8d84d4f3d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sky-dive-10.hqx archive
      on classic 68K. Boots cleanly to the title screen, starts active gameplay
      via File -> New Game, steers the skydiver horizontally with mouse
      movement, fires projectiles on mouse click with ammo and sound updates,
      and spawns enemy skydivers and fighter jets across 160 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8919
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
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sky-dive-10.hqx
    - https://github.com/benletchford/systemless/issues/8919
    license: Freeware (submitted to Info-Mac)
    rights_holder: Joe Flores
    permission: >-
      Submitted by the author (jflores@mines.edu) to the Info-Mac archive as
      freeware ("included free").
    notes: >-
      Original BinHex archive sky-dive-10.hqx (199,435 bytes, SHA-256
      40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6),
      containing the 68K standalone SkyDive 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sky-dive-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8919
    license: Freeware (submitted to Info-Mac)
    rights_holder: Joe Flores
    permission: >-
      Captured from the unchanged sky-dive-10.hqx archive running in
      Systemless.
---

![SkyDive 1.0 gameplay](incoming/sky-dive-10/screenshot.png)

**SkyDive 1.0** is a classic 68K Macintosh arcade shooter by Joe Flores (PURGE).
Steer your skydiver with the mouse and click to fire at incoming enemy divers
and fighter jets while managing your health, ammo, and altitude gauge.
