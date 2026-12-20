---
id: skydive-10
kind: game
title: SkyDive 1.0
summary: >-
  Classic Macintosh 68K freeware arcade skydiving shooter by PURGE (Joe Flores),
  where you battle enemy skydivers in freefall while managing health, ammo, and
  altitude before deploying your parachute to finish each level.
developer: PURGE (Joe Flores)
publisher: PURGE
year: 1995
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
    systemless_version: 9954e85bc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sky-dive-10.hqx archive on
      68K (SkyDive Folder/SkyDive 1.0). Verifies title screen, File -> New Game,
      live freefall gameplay with enemy skydiver projectiles, decreasing
      altitude bar, sound effect playback, and the Level Finished parachute
      landing screen across 440 frontend ticks (1007 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8466
runtime:
  executable_path: SkyDive Folder/SkyDive 1.0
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
    - https://github.com/benletchford/systemless/issues/8466
    license: Freeware
    rights_holder: Joe Flores (PURGE)
    permission: >-
      Submitted directly by the author (jflores@mines.edu) to the public
      Info-Mac archive as a free arcade game for unrestricted redistribution.
    notes: >-
      Original BinHex archive sky-dive-10.hqx (199,435 bytes, SHA-256
      40ae48376371ea4ce7fcaf2ecd66755fcc03e3d8eca13c5d93d18c9eaed4eba6)
      containing the 68K SkyDive 1.0 executable and its bundled resources.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/skydive-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8466
    license: Freeware
    rights_holder: Joe Flores (PURGE)
    permission: >-
      Captured from the unchanged sky-dive-10.hqx archive running in Systemless.
---

![SkyDive 1.0 gameplay](incoming/skydive-10/gameplay.png)

**SkyDive 1.0** is a classic Macintosh 68K freeware arcade skydiving shooter by
PURGE (Joe Flores). Leap into freefall, dodge and battle enemy skydivers while
tracking your health, ammo, and altitude gauge, and deploy your parachute to
land safely at the end of each level.
