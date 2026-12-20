---
id: escape-21
kind: game
title: Escape! 2.1
summary: >-
  Classic Macintosh Daleks-style turn-based strategy arcade game by John V.
  Holder where players navigate mazes collecting gems, weapons, mines, and
  extra lives while evading persistent pursuing robots.
developer: John V. Holder
publisher: John V. Holder
year: 1996
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: b1c5e3617
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged escape-21.hqx archive on
      PowerPC (Escape! (2.1)/Escape! (fat)). Verifies 256-color depth prompt
      (OK), shareware notice (Not Yet), Level 1 grid rendering with player, 5
      robots, 4 gems, HUD (LEVEL 01, SCORE 0000000, lives 2), and mouse-click
      grid movement with robot pursuit and collision across 345 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8452
runtime:
  executable_path: Escape! (2.1)/Escape! (fat)
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/escape-21.hqx
    expected_sha256: e2dd8ec149a8a099edb762b21e6205348553fd0dcc7dea160d4dcdd507691224
    expected_size: 334564
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/escape-21.hqx
    - https://github.com/benletchford/systemless/issues/8452
    license: Shareware
    rights_holder: John V. Holder
    permission: >-
      Classic Macintosh 30-day shareware evaluation submitted directly by the
      author John V. Holder (jvholder@northcoast.com) to the public Info-Mac
      archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive escape-21.hqx (334,564 bytes,
      SHA-256 e2dd8ec149a8a099edb762b21e6205348553fd0dcc7dea160d4dcdd507691224)
      containing fat PowerPC/68K executable Escape! (2.1)/Escape! (fat).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/escape-21/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8452
    license: Shareware
    rights_holder: John V. Holder
    permission: Captured from the unchanged escape-21.hqx archive running in Systemless.
---

![Escape! 2.1 gameplay](incoming/escape-21/gameplay.png)

**Escape! 2.1** is a classic Macintosh Daleks-inspired turn-based strategy
game by John V. Holder. Guide your character around the grid to collect gems,
sizzle bombs, mines, weapons, and extra lives while outmaneuvering relentless
pursuing robots. Version 2.1 is a fat PowerPC/68K shareware release featuring
native Power Macintosh code and multiple-monitor support.
