---
id: block-buster-002
kind: game
title: "Block Buster 0.02"
summary: >-
  Classic Macintosh 68K color breakout-style arcade game by John Barton
  featuring dual top-and-bottom paddles, textured destructible bricks, and
  one- or two-player modes.
developer: John Barton
publisher: John Barton
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "Block Buster 0.02/Block Buster 0.02"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: d5f7de183
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged block-buster-002.hqx
      archive on Classic 68K (Block Buster 0.02/Block Buster 0.02). Boots
      cleanly to the color breakout arena, opens File -> New Game to spawn the
      textured brick layout, dual paddles, and ball, and animates the ball
      dropping to and rebounding off the bottom paddle across 975 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8984
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/block-buster-002.hqx
    expected_sha256: b9501b84b9b80c6b0d9573db1485ba4f253361ecc8c2d67ba627da0627a8dce6
    expected_size: 290764
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/block-buster-002.hqx
    - https://github.com/benletchford/systemless/issues/8984
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: John Barton
    permission: >-
      Author-submitted freeware release uploaded directly to the Info-Mac
      archive by John Barton (john_barton@hotmail.com).
    notes: >-
      Original BinHex-encoded archive block-buster-002.hqx (290,764 bytes,
      SHA-256 b9501b84b9b80c6b0d9573db1485ba4f253361ecc8c2d67ba627da0627a8dce6),
      containing Block Buster 0.02/Block Buster 0.02.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/block-buster-002/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8984
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: John Barton
    permission: >-
      Captured from the unchanged block-buster-002.hqx archive running in
      Systemless.
---

![Block Buster 0.02 gameplay](incoming/block-buster-002/screenshot.png)

**Block Buster 0.02** is a classic 68K Macintosh color breakout-style arcade
game by John Barton. Use the top and bottom paddles in one- or two-player mode
to keep the ball in play and clear the textured bricks from the arena.
