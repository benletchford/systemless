---
id: orb-mazez
kind: game
title: Orb Mazez
summary: >-
  Classic 1991 Macintosh two-player split-screen 3D first-person maze battle
  game by Stephen Wilson (smw SOFTWARE) featuring random mazes, an automap
  toggle, and configurable keyboard controls.
developer: Stephen Wilson
year: 1991
architectures:
- 68k
default_architecture: 68k
category: FPS
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 8156d8a6d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged orbmazez.cpt archive on
      Classic 68K. Verified boot to the full-color title screen, Options ->
      Define Keys dialog, Control -> Start game into the two-player split-screen
      3D maze, turning and moving both players (s/d/e and 4/6), toggling the
      automap (r), and firing (q, decrementing ammo from 003 to 002 with sound
      output) across 274 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9725
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/orbmazez.cpt
    expected_sha256: 2c32237f255f408cb91201aafccb1a4e8ae65322def14f6d02f64b583df5d231
    expected_size: 203136
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/orbmazez.cpt
    - https://github.com/benletchford/systemless/issues/9725
    license: Shareware
    rights_holder: Stephen Wilson
    permission: >-
      Shareware distribution as stated on the in-game title screen ("$10
      SHAREWARE — Copyright 1990-91 Stephen Wilson, smw SOFTWARE. The latest
      version should be able to be obtained from the archives at Stanford
      University (36.44.0.6).").
    notes: >-
      Original Compact Pro archive orbmazez.cpt (203,136 bytes, SHA-256
      2c32237f255f408cb91201aafccb1a4e8ae65322def14f6d02f64b583df5d231)
      containing the Classic 68K Macintosh application Orb Mazez 1.0 beta 2 by
      Stephen Wilson (smw SOFTWARE).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/orb-mazez/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9725
    license: Shareware
    rights_holder: Stephen Wilson
    permission: >-
      Captured from the unchanged orbmazez.cpt archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 640x460 screenshot of Orb Mazez 1.0 beta 2 running on Classic
      68K showing the two-player split-screen 3D first-person maze view, score,
      ammo, direction, and level HUD.
---

![Orb Mazez 1.0 beta 2 gameplay screenshot showing two-player split-screen 3D maze corridors with score, ammo, and direction indicators](incoming/orb-mazez/screenshot.png)

*Orb Mazez* is a 1991 Macintosh shareware two-player split-screen 3D
first-person maze battle game written by **Stephen Wilson** (*smw SOFTWARE*).

Choose **Control → Start game** (`⌘N`) to enter a randomly generated maze.
Player 1 uses **E** / **X** to move forward and backward, **S** / **D** to turn
left and right, **A** to turn around, **Q** to fire, **R** to toggle the map,
and **T** to scramble. Player 2 uses **8** / **2** to move, **4** / **6** to
turn, **7** to turn around, **5** to fire, **3** to toggle the map, and **1**
to scramble. Controls can be customized via **Options → Define Keys…** (`⌘K`).
