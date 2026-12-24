---
id: juggler-18
kind: game
title: Juggler 1.8
summary: >-
  Classic PowerPC Macintosh juggling simulator by Jim DeVona featuring
  multi-colored arcing spheres, customizable simulation parameters, and
  high-score tracking.
developer: Jim DeVona
publisher: Jim DeVona
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  executable_path: Juggler/Juggler 1.8
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 0845da89c
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged juggler.hqx archive on
      PowerPC (Juggler/Juggler 1.8). Boots cleanly to the title screen and
      high-score table, opens the Preferences dialog (left/right hand keys,
      object count, margin of error, acceleration, framerate limit), launches
      active juggling gameplay with animated spheres and live HUD (speed,
      cycles, score), transitions to the game-over summary on a dropped ball,
      and returns cleanly to the title screen across 204 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8972
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/juggler.hqx
    expected_sha256: bd9b2bef4291ff95cc064da772bc8f608ba72805618e1affafad9187e784637f
    expected_size: 131736
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/juggler.hqx
    - https://github.com/benletchford/systemless/issues/8972
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Jim DeVona
    permission: >-
      Author-submitted release uploaded directly to the Info-Mac archive by
      Jim DeVona (anoved@softhome.net).
    notes: >-
      Original BinHex-encoded archive juggler.hqx (131,736 bytes, SHA-256
      bd9b2bef4291ff95cc064da772bc8f608ba72805618e1affafad9187e784637f),
      containing Juggler 1.8 (PowerPC).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/juggler-18/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8972
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: Jim DeVona
    permission: >-
      Captured from the unchanged juggler.hqx archive running in Systemless.
---

![Juggler 1.8 gameplay](incoming/juggler-18/screenshot.png)

**Juggler 1.8** is a Classic PowerPC Macintosh juggling simulator by Jim
DeVona. Time your left- and right-hand catches to keep multi-colored spheres
cascading across the screen, track your cycles and score on the high-score
table, and customize the number of objects, margin of error, acceleration, and
controls in Preferences.
