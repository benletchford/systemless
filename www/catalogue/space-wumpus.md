---
id: space-wumpus
kind: game
title: Space Wumpus
summary: >-
  Classic 1996 Macintosh Hunt the Wumpus deduction game by Andrew Walters set
  aboard the doomed exploration vessel SS Earhart.
developer: Andrew Walters
publisher: Andrew Walters
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: Space Wumpus 1.0
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 62a860f8b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged space-wumpus.hqx archive
      on 68K (Space Wumpus 1.0). Boots cleanly to the SS Earhart ship map,
      moves between rooms on click (Main Computer, Reactor Control), reveals
      acrid-odor and fire-warning hazard indicators, and runs across 244
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8950
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/space-wumpus.hqx
    expected_sha256: 554e83fe2efb5b1010f64d6725b7d1383175689bdaf8b9b3ebcf5b97cc48615c
    expected_size: 117274
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/space-wumpus.hqx
    - https://github.com/benletchford/systemless/issues/8950
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Andrew Walters
    permission: >-
      Author-submitted freeware uploaded directly to the Info-Mac archive by
      Andrew Walters (andreww@farallon.com).
    notes: >-
      Original BinHex-encoded StuffIt archive space-wumpus.hqx (117,274 bytes,
      SHA-256
      554e83fe2efb5b1010f64d6725b7d1383175689bdaf8b9b3ebcf5b97cc48615c),
      containing Space Wumpus 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/space-wumpus/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8950
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Andrew Walters
    permission: >-
      Captured from the unchanged space-wumpus.hqx archive running in
      Systemless.
---

![Space Wumpus gameplay](incoming/space-wumpus/screenshot.png)

**Space Wumpus** is a 1996 classic Macintosh adaptation of *Hunt the Wumpus* by
Andrew Walters. Trapped aboard the damaged exploration vessel SS Earhart with a
sleeping alien, explore the ship room by room, deduce the creature's location
from radiation, fire, and odor warnings, and blast it into space before it
eats you.
