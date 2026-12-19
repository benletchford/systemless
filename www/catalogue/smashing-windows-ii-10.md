---
id: smashing-windows-ii-10
kind: game
title: Smashing Windows II 1.0
summary: >-
  Classic Macintosh Space Invaders-style arcade shooter by Richard Bannister
  (Titan Software) where a Happy Mac blasts waves of marching Windows logos
  across scenic 256-colour space backdrops.
developer: Richard Bannister
publisher: Titan Software
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 59060394e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged smashing-windows.hqx archive
      on PowerPC at 640x480 / 8-bit color. Starts Level 1 via File -> New Game,
      verifies the scenic lunar/Earth/Jupiter backdrop, marching Windows logo
      enemies, enemy projectiles, Happy Mac player movement, missile firing,
      enemy destruction (Score 0 -> 20), and timer countdown across 339 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8442
runtime:
  executable_path: Smashing Windows II v1.0/Smashing Windows II
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/smashing-windows.hqx
    expected_sha256: 0e78aaaaef65ab7e0103e9d5174ffcaa7db72860ff5f4443ece772fff97913dd
    expected_size: 693964
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/smashing-windows.hqx
    - https://github.com/benletchford/systemless/issues/8442
    license: Freeware
    rights_holder: Richard Bannister / Titan Software
    permission: >-
      Classic Macintosh freeware arcade game ("This software is free." on splash
      screen) submitted directly by Richard Bannister (titan@indigo.ie) to the
      public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive smashing-windows.hqx (693,964 bytes,
      SHA-256 0e78aaaaef65ab7e0103e9d5174ffcaa7db72860ff5f4443ece772fff97913dd)
      containing Smashing Windows II v1.0/Smashing Windows II.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/smashing-windows-ii-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8442
    license: Freeware
    rights_holder: Richard Bannister / Titan Software
    permission: Captured from the unchanged smashing-windows.hqx archive running in Systemless.
---

![Smashing Windows II 1.0 gameplay](incoming/smashing-windows-ii-10/gameplay.png)

**Smashing Windows II 1.0** (*The Revenge of the Mac*) is a classic Macintosh
Space Invaders-style arcade shooter by Richard Bannister (Titan Software). Move
your Happy Mac horizontally with the mouse and click to fire missiles at
marching waves of Windows logos while dodging falling bombs across 256-colour
space backdrops, with customizable enemy sprites and backdrops.
