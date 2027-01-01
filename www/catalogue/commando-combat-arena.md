---
id: commando-combat-arena
kind: game
title: "Commando Combat Arena"
summary: >-
  1998 Macintosh 68K side-view one-on-one arena combat game by Chris Worden,
  featuring DeathMatch, Chino Doll, King of the Hill, and Self Serve modes
  across roughly 30 levels built with the Sprite Animation Toolkit.
developer: Chris Worden
publisher: Chris Worden
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 84e7c2b4e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cca.hqx BinHex archive
      on 68K. Verified startup into the 640x480 attract-mode arena with menu
      bar (File, DeathMatch, Chino Doll, King of the Hill, Self Serve),
      opening the DeathMatch menu and starting Sideways Teacups, player and
      bystander spawning, grenade pickup spawning, and keyboard input across
      275 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9811
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cca.hqx
    expected_sha256: 9b0fcb1cabc1c25b0b67a750e81a0eacf6bfa34babb3e4090b1e9313c27ba0b9
    expected_size: 427285
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cca.hqx
    - https://github.com/benletchford/systemless/issues/9811
    license: Freeware
    rights_holder: Chris Worden
    permission: >-
      Freely redistributable Freeware submitted directly by the author Chris
      Worden to the Info-Mac archive on 1999-09-10.
    notes: >-
      Original BinHex-encoded StuffIt archive cca.hqx (427,285 bytes, SHA-256
      9b0fcb1cabc1c25b0b67a750e81a0eacf6bfa34babb3e4090b1e9313c27ba0b9)
      containing Commando Combat Arena.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/commando-combat-arena/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9811
    license: Freeware
    rights_holder: Chris Worden
    permission: >-
      Captured from the unchanged cca.hqx archive running in Systemless on 68K.
    notes: >-
      640-by-480 content-only screenshot of Commando Combat Arena running on
      68K in DeathMatch mode (Sideways Teacups), showing both commandos,
      civilian bystanders, central grenade pickup, and player health/score HUD.
---

![Commando Combat Arena gameplay screenshot showing the Sideways Teacups DeathMatch arena with both commandos, bystanders, grenade pickup, and HUD](incoming/commando-combat-arena/screenshot.png)

*Commando Combat Arena* is a 1998 Macintosh 68K side-view 1- or 2-player
arena combat game by Chris Worden, with music by George Kouba, Jr. and sprite
graphics powered by Ingemar Ragnemalm's Sprite Animation Toolkit. It offers
roughly 30 levels across DeathMatch, Chino Doll, King of the Hill, and Self
Serve modes, with selectable tilesets, weapon pickups, and configurable arena
effects.
