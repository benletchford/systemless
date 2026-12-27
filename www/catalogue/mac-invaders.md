---
id: mac-invaders
kind: game
title: "Mac Invaders 1.10 Beta"
summary: >-
  1997 PowerPC classic Macintosh shareware Space Invaders arcade game by Bone
  Head Projects featuring ray-traced sprites, destructible metallic shields,
  digitized sound, two-player modes, and turbo gameplay.
developer: "Bone Head Projects"
publisher: "Bone Head Projects"
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-28"
    tester: Catalogue maintainer
    systemless_version: fc1b1346b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mac Invaders V1.10 Beta
      BinHex archive (Mac Invaders V1.10/Mac Invaders PPC) on PowerPC.
      Dismisses the shareware dialog with Return, renders the fullscreen
      ray-traced title menu, starts a one-player standard game with S, and
      responds to Right Arrow movement and Spacebar firing (eroding the
      destructible metallic shield) across 650 frontend ticks (650 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9325
runtime:
  executable_path: "Mac Invaders V1.10/Mac Invaders PPC"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mac-invaders-110.hqx
    expected_sha256: 4ea5ff95ebd23ce5efccde6cd87212158e748979cfcac1331b370f2456ad18ec
    expected_size: 800063
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mac-invaders-110.hqx
    - https://github.com/benletchford/systemless/issues/9325
    license: Shareware
    rights_holder: "Bone Head Projects"
    permission: >-
      Freely redistributable classic Macintosh shareware arcade game ($10
      shareware) submitted directly by the author (hallan@origin.demon.co.uk,
      Bone Head Projects) to the Info-Mac archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Mac Invaders V1.10 Beta (800,063
      bytes, SHA-256
      4ea5ff95ebd23ce5efccde6cd87212158e748979cfcac1331b370f2456ad18ec).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mac-invaders/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9325
    rights_holder: "Bone Head Projects"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Mac
      Invaders 1.10 Beta classic Macintosh application.
    notes: >-
      Content-only 640x480 gameplay capture of Mac Invaders 1.10 Beta on
      PowerPC showing the ray-traced invader formation, destructible metallic
      shields, enemy lasers, and player cannon with no Classic Mac menu bar or
      host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mac-invaders-110.hqx
- https://github.com/benletchford/systemless/issues/9325
---

![Mac Invaders 1.10 Beta gameplay](incoming/mac-invaders/screenshot.png)

Defend Earth against waves of ray-traced alien invaders in **Mac Invaders 1.10
Beta** (1997), a PowerPC classic Macintosh shareware arcade game by **Bone Head
Projects**. Hide behind four destructible metallic shields, dodge incoming red
lasers, and clear each formation in standard or turbo mode.

## Controls

- Press **Return** to dismiss the startup shareware dialog.
- Press **S** on the title screen to start a game, **P** to toggle one- or
  two-player mode, **G** to switch between Standard and Turbo game modes, and
  **C** to configure controls.
- Use the **Left** and **Right** arrow keys (or configured keys/mouse) to move
  your cannon and **Space** to fire.
