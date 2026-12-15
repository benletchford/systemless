---
id: 3d-cannon
kind: game
title: 3-D Cannon
summary: >-
  Classic Macintosh 3-D polygon artillery game by Bill Corbett where two players
  command cannons on a texture-mapped fractal mountain and take turns firing shells
  with a dynamic projectile-following camera.
developer: Bill Corbett
publisher: Bill Corbett
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: bb7b4c21f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged 3-D Cannon BinHex archive (3-D
      Cannon/3-D Cannon(FAT)) on PowerPC at 800x600. Boots to the shareware
      registration dialog, dismisses via Later, starts a 1 Player match, renders the
      texture-mapped 3-D fractal mountain overhead map with Red and Blue bases, switches to Red's
      first-person 3-D aiming view via MAP, fires via Fire!, and transitions to Blue's
      turn across 1,053 frontend ticks (1,053 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7735
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: bb7b4c21f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 3-D Cannon BinHex archive (3-D
      Cannon/3-D Cannon(FAT)) on Classic 68K at 800x600. Completes the same boot,
      Later, 1 Player, MAP, and Fire! sequence with flat-shaded 3-D polygon rendering across
      1,053 frontend ticks (1,653 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7735
runtime:
  executable_path: 3-D Cannon/3-D Cannon(FAT)
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e55967c78872c7741c70c8b8b422c01df89cbc040e2534f0715c400d2fb94aa8
    size_bytes: 821991
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/3d-cannon.hqx
    - https://github.com/benletchford/systemless/issues/7735
    license: Shareware
    rights_holder: Bill Corbett
    permission: >-
      Shareware ($10 registration, playable unregistered version) submitted by the
      author Bill Corbett (billc@CS.Stanford.EDU) to the public Info-Mac archive.
    notes: >-
      Original BinHex-encoded StuffIt archive containing 3-D Cannon FAT binary
      (821,991 bytes, SHA-256
      e55967c78872c7741c70c8b8b422c01df89cbc040e2534f0715c400d2fb94aa8).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b2763e98cd33505b7073776ef86a07b97b91c07c31eb170e2be6ffd70241753f
    size_bytes: 29885
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7735
    rights_holder: Bill Corbett
    permission: >-
      Fresh Systemless capture from the freely redistributable 3-D Cannon Macintosh
      shareware distribution.
    notes: >-
      401-by-321 content-only PowerPC gameplay capture showing 3-D Cannon's overhead
      texture-mapped 3-D fractal mountain map with Red and Blue cannon bases and the
      aiming, velocity, and Fire! controls, excluding the Classic Mac menu bar and window
      frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/3d-cannon.hqx
- https://github.com/benletchford/systemless/issues/7735
---

![3-D Cannon gameplay](https://assets.systemless.org/catalogue/media/sha256/b2/b2763e98cd33505b7073776ef86a07b97b91c07c31eb170e2be6ffd70241753f.png)

3-D Cannon is a classic Macintosh 3-D polygon artillery game by Bill Corbett for
PowerPC and 68K Macs. Command stationary cannons perched on a texture-mapped
fractal mountain, switch between the overhead **MAP** and first-person aiming
view, dial in your bullet velocity, and press **Fire!** as the camera follows
your shell through the air.
