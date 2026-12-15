---
id: ping-pong-deluxe
kind: game
title: Ping Pong Deluxe
summary: >-
  Classic Macintosh 256-color two-player arcade Pong game by John Dalgliesh
  (Slipped Disk Software) featuring power-up items, weapons, digitized sounds, and a
  four-channel soundtrack.
developer: John Dalgliesh
publisher: Slipped Disk Software
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 88fa649b4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Ping Pong Deluxe BinHex archive
      on Classic 68K at 640x480 and 8-bit 256-color depth. Boots cleanly to the splash
      screen, dismisses to the animated main menu, opens Game Preferences via P,
      starts Round 1 via OK, and renders the 256-color arena with Player 1 and Player 2
      HUDs, top/bottom metallic paddles, moving ball, and power-up item across 600 frontend
      ticks (1200 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7775
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8a9122613ed307cfce4199fd3678712f43658f189f0326aac7c137de306baa12
    size_bytes: 648344
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ping-pong-deluxe.hqx
    - https://github.com/benletchford/systemless/issues/7775
    license: Freeware
    rights_holder: John Dalgliesh (Slipped Disk Software)
    permission: "Author-submitted Info-Mac freeware distribution by John Dalgliesh (johnd@geko.com.au, Slipped Disk Software): \"ABSOLUTELY FREE! YOU GET THE LOT! NO SHAREWARE FEES!\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K Ping Pong
      Deluxe application (648,344 bytes, SHA-256
      8a9122613ed307cfce4199fd3678712f43658f189f0326aac7c137de306baa12).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7b7c39d8a7a4f1c317072c03da678b9109892765be9b72de7e08bf57c988954e
    size_bytes: 397461
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7775
    rights_holder: John Dalgliesh (Slipped Disk Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Ping Pong Deluxe
      Macintosh freeware distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing Round 1 active
      play with Player 1 and Player 2 HUDs, top and bottom metallic paddles, bouncing
      ball, power-up item, and no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ping-pong-deluxe.hqx
- https://github.com/benletchford/systemless/issues/7775
---

Ping Pong Deluxe is a Classic Macintosh 256-color two-player arcade Pong game by
John Dalgliesh (Slipped Disk Software). Face off in real-time rounds with
collectible power-ups, "Anti-OtherGuy" weapons, digitized sound effects, and a
four-channel soundtrack.

![Ping Pong Deluxe gameplay](https://assets.systemless.org/catalogue/media/sha256/7b/7b7c39d8a7a4f1c317072c03da678b9109892765be9b72de7e08bf57c988954e.png)
