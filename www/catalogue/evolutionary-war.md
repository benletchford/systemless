---
id: evolutionary-war
kind: game
title: Evolutionary War 1.0
summary: >-
  Classic PowerPC Macintosh genetic-strategy board game by Grant Schindler
  where players command evolving populations of organisms that move, clone,
  mate, and battle across an 8x8 arena based on their strength, intelligence,
  speed, and fertility traits.
developer: Grant Schindler
publisher: Grant Schindler
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: d619a7e23
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged evolotionary-war.hqx
      archive on PowerPC. Launches cleanly to the evolutionary war title
      screen, starts a new game into the 8x8 board with 8 orange and 8 green
      organisms, displays genetic traits (strength, intelligence, speed,
      fertility) on organism selection, and advances the selected orange
      organism into an adjacent empty square across 465 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8936
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/evolotionary-war.hqx
    expected_sha256: ba12cdf540cac674e7073e9924fc0f1e953ada5ce616a7d308686a311f74957d
    expected_size: 1588562
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/evolotionary-war.hqx
    - https://github.com/benletchford/systemless/issues/8936
    license: Freeware (author-submitted to Info-Mac with CD-ROM redistribution grant)
    rights_holder: Grant Schindler
    permission: >-
      Author-submitted freeware uploaded directly to the Info-Mac archive by
      Grant Schindler (gte130n@prism.gatech.edu) with an explicit
      redistribution grant: "Feel free to include this on any and all cd-roms."
    notes: >-
      Original BinHex archive evolotionary-war.hqx (1,588,562 bytes, SHA-256
      ba12cdf540cac674e7073e9924fc0f1e953ada5ce616a7d308686a311f74957d),
      containing the PowerPC Evolutionary War 0.9 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/evolutionary-war/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8936
    license: Freeware (author-submitted to Info-Mac with CD-ROM redistribution grant)
    rights_holder: Grant Schindler
    permission: >-
      Captured from the unchanged evolotionary-war.hqx archive running in
      Systemless.
---

![Evolutionary War 1.0 gameplay](incoming/evolutionary-war/screenshot.png)

**Evolutionary War 1.0** is a PowerPC Macintosh genetic-strategy board game by
Grant Schindler. Players guide competing populations of organisms across an 8x8
board—moving, cloning, mating, and attacking while evolving higher strength,
intelligence, speed, and fertility to eliminate the opposing population.
