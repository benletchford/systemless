---
id: speed-demon-122
kind: game
title: "Speed Demon 1.2.2"
summary: >-
  PowerPC 3D combat racing game by Cerberus Development featuring texture-mapped
  highways across Interstate 90, Demolition Derby arenas, and mounted weapons.
developer: Cerberus Development (Frank Kane)
publisher: Cerberus Development
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 0af8dd703
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged speed-demon-122.hqx BinHex
      archive on PowerPC (default executable Speed Demon 1.2.2/Speed Demon).
      Verified startup through the single-player network notice, shareware
      dialog, Cerberus Development splash, spinning 3D main menu, NEW GAME ->
      Route 90 (Interstate 90) -> GO -> SELECT CAR -> GO, Massachusetts 3D
      highway countdown, and active mouse-control driving and steering across
      2,521 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9849
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/speed-demon-122.hqx
    expected_sha256: 89dababa7008998fe5fcaba6cd82e14f7fd5877e417a97c796251066ecaec347
    expected_size: 7826138
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/speed-demon-122.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9849
    license: Shareware
    rights_holder: Cerberus Development (Frank Kane)
    permission: >-
      Freely redistributable shareware submitted directly by author Frank Kane
      (Cerberus Development) to the public Info-Mac Macintosh arcade games
      archive (info-mac/game/arc/speed-demon-122.hqx).
    notes: >-
      Original BinHex archive speed-demon-122.hqx (7,826,138 bytes, SHA-256
      89dababa7008998fe5fcaba6cd82e14f7fd5877e417a97c796251066ecaec347)
      containing the PowerPC Speed Demon 1.2.2 application, Route 90 and
      Demolition Derby tracks, 3DMF models, Register utility, and Speed Demon
      Settings.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/speed-demon-122/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9849
    license: Shareware
    rights_holder: Cerberus Development (Frank Kane)
    permission: >-
      Captured from the unchanged speed-demon-122.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      640-by-480 content-only screenshot of Speed Demon 1.2.2 running on PowerPC
      during the Massachusetts Interstate 90 race, showing the cockpit steering
      wheel, speedometer at 24 MPH, shields gauge, radar, timer, rival car ahead,
      and a mounted weapon pickup on the highway.
---

![Speed Demon 1.2.2 gameplay screenshot showing the 3D cockpit view racing down Interstate 90 in Massachusetts with the steering wheel, speedometer, shields gauge, rival car ahead, and weapon pickup on the road](incoming/speed-demon-122/screenshot.png)

*Speed Demon 1.2.2* is a 1997 PowerPC 3D combat racing game by Cerberus
Development (Frank Kane). Players race across texture-mapped highways on
Interstate 90 or battle rivals in Demolition Derby mode while picking up
machine guns, missile launchers, oil shooters, and phasers to eliminate
opponents.

By default, *Speed Demon* uses **Mouse Control** (steer left/right with the
mouse and hold the mouse button to accelerate), and **Keyboard Control** can be
enabled and customized from **PREFS.** on the main menu. The unregistered
shareware release includes the Massachusetts stage of Interstate 90 and
Demolition Derby mode.
