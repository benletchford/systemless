---
id: smallgame
kind: game
title: SmallGame
summary: >-
  1995 classic Macintosh 68K and PowerPC vertical-scrolling shoot-'em-up by
  Yves Schmid (Virtually Unlimited) featuring 256-color animated sprites and
  multi-channel sound.
developer: Yves Schmid (Virtually Unlimited)
publisher: Virtually Unlimited
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 178b3f169
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged small-game.hqx archive
      on PowerPC (SmallGame folder/SmallGame (FAT)). Verifies booting directly
      into 256-color vertical-scrolling shoot-'em-up gameplay, moving left and
      right with arrow keys, firing projectiles with Spacebar, destroying
      enemies with explosion animations, and updating Score (0 -> 30 -> 60)
      and Life bar, with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8844
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 178b3f169
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged small-game.hqx archive
      on 68K (SmallGame folder/SmallGame (FAT)). Verifies booting directly
      into 256-color vertical-scrolling shoot-'em-up gameplay, moving left and
      right with arrow keys, firing projectiles with Spacebar, destroying
      enemies, and updating Score (0 -> 60), with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8844
runtime:
  executable_path: SmallGame folder/SmallGame (FAT)
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/small-game.hqx
    expected_sha256: b8827dc7a1ed2b6430168737aaa5a0fd9da0dea7ceaee185b65e705eea50d4ea
    expected_size: 419408
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/small-game.hqx
    - https://github.com/benletchford/systemless/issues/8844
    license: Freeware (freely redistributable)
    rights_holder: Yves Schmid (Virtually Unlimited)
    permission: >-
      Submitted directly by the author Yves Schmid (main@virtually.mcnet.ch,
      Virtually Unlimited, SNC) to the Info-Mac archive as freely
      redistributable freeware with source code included.
    notes: >-
      Original BinHex archive small-game.hqx (419,408 bytes, SHA-256
      b8827dc7a1ed2b6430168737aaa5a0fd9da0dea7ceaee185b65e705eea50d4ea).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/smallgame/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8844
    license: Freeware (freely redistributable)
    rights_holder: Yves Schmid (Virtually Unlimited)
    permission: >-
      Captured from the unchanged small-game.hqx archive running in
      Systemless.
---

![SmallGame gameplay](incoming/smallgame/screenshot.png)

**SmallGame** is a 1995 classic Macintosh fat-binary (68K and PowerPC)
vertical-scrolling shoot-'em-up by Yves Schmid (Virtually Unlimited), built
with the Animation Class Library and featuring 256-color animated sprites and
multi-channel sound.
