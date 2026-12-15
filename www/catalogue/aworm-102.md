---
id: aworm-102
kind: game
title: aWorm 1.0.2
summary: >-
  Classic Macintosh 68K single- or two-player Nibbles-style worm arcade game by
  Toni Lääveri (Serpent Software) with 30+ levels, textured 256-color graphics, and
  stereo sound.
developer: Toni Lääveri (Serpent Software)
publisher: Serpent Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: bee11dc2a
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged aWorm 1.0.2 BinHex archive on Classic 68K at 800x600. Dismisses the shareware trial dialog (Not yet), clicks Start Game on the title screen, dismisses Level 1 Get Ready! (Dots Left: 10), and steers the green Player 1 worm with arrow-key input while the red worm advances simultaneously in the arena with the yellow target dot visible across 545 frontend ticks with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7812
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: f4c40cca414c813c360ce3caa5ec55999d7e0dde4c237fcd79fa20d8758aa9ee
    size_bytes: 548383
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/aworm-102.hqx
    - https://github.com/benletchford/systemless/issues/7812
    license: Shareware
    rights_holder: Toni Lääveri (Serpent Software)
    permission: >-
      Author-submitted Info-Mac shareware distribution by Toni Lääveri
      (tolaave@hotmail.com, Serpent Software, 1998), freely redistributable as a 30-day $10 shareware
      trial.
    notes: >-
      Original BinHex-encoded StuffIt archive containing aWorm 1.0.2 for Classic 68K
      Macintosh (548,383 bytes, SHA-256
      f4c40cca414c813c360ce3caa5ec55999d7e0dde4c237fcd79fa20d8758aa9ee).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d4c09d5eaeb770f9c3214ea6b99b8593fd76d2e782c278d9f2d0e7e825d21b3c
    size_bytes: 8864
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7812
    rights_holder: Toni Lääveri (Serpent Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable aWorm 1.0.2 Macintosh
      Info-Mac shareware distribution.
    notes: >-
      512-by-342 content-only Classic 68K gameplay capture showing Level 1 with the
      green Player 1 worm turning right, the red worm advancing downward, the yellow
      target dot, and the Score/Lives HUD bar, with no Classic Mac menu bar or window
      chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/aworm-102.hqx
- https://github.com/benletchford/systemless/issues/7812
---

aWorm 1.0.2 is a classic Macintosh Nibbles-style worm arcade game by Toni
Lääveri (Serpent Software) supporting one or two players across more than 30
levels with textured 256-color graphics and stereo sound.
