---
id: spacestation-pheta-27
kind: game
title: Spacestation Pheta 2.7
summary: >-
  Classic Macintosh 68K multi-screen climbing and platformer game by Tad Woods
  (T&T Software) featuring 100 built-in screens, cannons, transporters, secret
  ladders, digitized sounds, and a built-in level editor.
developer: Tad Woods (T&T Software)
publisher: T&T Software
year: 1995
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
    systemless_version: ca7aa0eca
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Spacestation Pheta 2.7 BinHex
      archive (Spacestation Pheta 2.7/Spacestation Pheta) on 68K at 800x600. Boots
      to the shareware notice dialog, dismisses it via Not Yet to the title screen,
      starts Screen 1 via Pheta -> Play, and moves the spaceman across the bottom
      platform with keyboard input (L) while the Oxygen bar depletes across 343
      frontend ticks (915 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7731
runtime:
  executable_path: Spacestation Pheta 2.7/Spacestation Pheta
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-station-pheta-27.hqx
    expected_sha256: d053d1d7f94fdfb8ea482a924ca330171b350a17e3372dd700f10a28da79d056
    expected_size: 233288
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-station-pheta-27.hqx
    - https://github.com/benletchford/systemless/issues/7731
    license: Shareware
    rights_holder: Tad Woods (T&T Software)
    permission: >-
      Shareware ($9.95 registration) submitted directly by author Tad Woods to the
      public Info-Mac archive. The in-app startup dialog explicitly grants
      redistribution permission for unregistered copies: "Distribute only copies of
      the game with a status (above) of UNREGISTERED."
    notes: >-
      Original BinHex-encoded archive containing Spacestation Pheta 2.7 (233,288
      bytes, SHA-256
      d053d1d7f94fdfb8ea482a924ca330171b350a17e3372dd700f10a28da79d056).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spacestation-pheta-27/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7731
    rights_holder: Tad Woods (T&T Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Spacestation Pheta
      2.7 Macintosh shareware distribution.
    notes: >-
      448-by-320 content-only 68K gameplay capture showing Spacestation Pheta 2.7
      on Screen 1 with the spaceman running across the bottom platform, the Oxygen
      bar depleting, and the key and exit door visible, excluding the Classic Mac
      menu bar, window border, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-station-pheta-27.hqx
- https://github.com/benletchford/systemless/issues/7731
---

Spacestation Pheta 2.7 is a classic Macintosh 68K multi-screen climbing and
platformer game by Tad Woods (T&T Software). Climb ladders, avoid hazards,
collect the key, and reach the exit door before your oxygen runs out across
100 built-in screens (10 playable in the unregistered shareware release).
