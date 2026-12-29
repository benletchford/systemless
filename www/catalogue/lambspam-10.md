---
id: lambspam-10
kind: game
title: Lambspam 1.0
summary: >-
  Classic Macintosh 68K shareware arcade game by David Christmass where players
  move a typewriter across the pasture and fire messages upward to feed
  descending sheep while dodging hazards.
developer: David Christmass
publisher: David Christmass
year: 2004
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
    systemless_version: 22dc54fea
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged lambspam-10.hqx archive on
      Classic 68K (Lambspam v1/Lambspam v1.0). Verifies opening Game -> New
      game, rendering the full-screen playfield and HUD (Score: 0, Level: 1,
      Spammail: None), tracking mouse movement for the typewriter sprite, and
      firing message projectiles toward descending sheep across 250 frontend
      ticks (807 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8510
runtime:
  executable_path: Lambspam v1/Lambspam v1.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/lambspam-10.hqx
    expected_sha256: 6f454c94b4a18c2ba446155db365ce590a13f661328ccf89ef32d817230f06e5
    expected_size: 1551377
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/lambspam-10.hqx
    - https://github.com/benletchford/systemless/issues/8510
    license: Shareware
    rights_holder: David Christmass
    permission: >-
      Shareware by David Christmass (davidchristmass@netscape.net), submitted by
      the author for public distribution through the Info-Mac archive.
    notes: >-
      Original BinHex archive lambspam-10.hqx (1,551,377 bytes, SHA-256
      6f454c94b4a18c2ba446155db365ce590a13f661328ccf89ef32d817230f06e5)
      containing the Classic 68K Lambspam v1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/lambspam-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8510
    license: Shareware
    rights_holder: David Christmass
    permission: >-
      Captured from the unchanged lambspam-10.hqx archive running in Systemless.
---

![Lambspam 1.0 gameplay](incoming/lambspam-10/gameplay.png)

**Lambspam 1.0** is a classic Macintosh 68K shareware arcade game by David
Christmass. Players steer a typewriter across the pasture and launch messages
upward to feed descending sheep while navigating academic hazards and collecting
bonuses.
