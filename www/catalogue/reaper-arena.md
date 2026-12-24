---
id: reaper-arena
kind: game
title: Reaper Arena
summary: >-
  Classic 1999 Macintosh side-view action shooter by Ryan Foltz (Epic Banana)
  featuring six weapons, ten animated enemy types, and four missions across
  nine levels.
developer: Ryan Foltz (Epic Banana)
publisher: Epic Banana
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: Reaper Arena ƒ/Reaper Arena
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 3d260d894
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged reaper-arena.hqx archive
      on 68K (Reaper Arena ƒ/Reaper Arena). Boots cleanly to the title screen,
      enters Mission 1 on clicking START, renders crisp color sprites and HUD,
      and runs live side-view gameplay with keyboard input across 288 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8948
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/reaper-arena.hqx
    expected_sha256: d16d5ad7a18465587c765b1c86a04801137e98ef156a10b5e3269ab4f92f53ed
    expected_size: 482358
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/reaper-arena.hqx
    - https://github.com/benletchford/systemless/issues/8948
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Ryan Foltz (Epic Banana)
    permission: >-
      Author-submitted freeware uploaded directly to the Info-Mac archive by
      Ryan Foltz (foltz@mix-net.net) on 1999-06-07.
    notes: >-
      Original BinHex-encoded StuffIt archive reaper-arena.hqx (482,358 bytes,
      SHA-256
      d16d5ad7a18465587c765b1c86a04801137e98ef156a10b5e3269ab4f92f53ed),
      containing the Reaper Arena application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/reaper-arena/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8948
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Ryan Foltz (Epic Banana)
    permission: >-
      Captured from the unchanged reaper-arena.hqx archive running in
      Systemless.
---

![Reaper Arena gameplay](incoming/reaper-arena/screenshot.png)

**Reaper Arena** is a 1999 classic Macintosh side-view action shooter by Ryan
Foltz (Epic Banana). Take control of a commando across four missions and nine
levels, battling ten animated enemy types with six weapons and explosive
projectiles.
