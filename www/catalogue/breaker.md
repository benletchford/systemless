---
id: breaker
kind: game
title: Breaker 1.5.0
summary: >-
  Classic Macintosh 68K shareware 256-color arcade game by Tom Spreen blending
  Centipede and Pac-Man on a constantly changing playfield of Eaties, brick Breakers,
  Runners, and RadZones.
developer: Tom Spreen
publisher: Tom Spreen
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: f1b95f3e7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Breaker 1.5.0 BinHex/StuffIt
      archive (Breaker 1.5.0 ƒ/Breaker 1.5.0) on Classic 68K. Renders the color title
      splash, dismisses on click, starts a new game via File -> New Game, renders the
      256-color playfield and HUD, responds to Right and Down arrow movement, increments
      Score from 0 to 66, animates enemies, and handles brick collision across 434
      frontend ticks (1006 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7462
runtime:
  executable_path: Breaker 1.5.0 ƒ/Breaker 1.5.0
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5bdf88ec2148337d684759f32f175d3c8eaa0e756224915d257b906f10c1b88f
    size_bytes: 387149
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/breaker-150.hqx
    - https://github.com/benletchford/systemless/issues/7462
    license: Shareware
    rights_holder: Tom Spreen
    permission: "Author-submitted shareware in the original Info-Mac distribution (breaker-150.hqx, From: TomSpreen@aol.com, Subject: Breaker 1.5.0 (an arcade game))."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Breaker 1.5.0 (68K), Breaker
      1.5.0 - READ ME!, and Breaker Version History (387,149 bytes, SHA-256
      5bdf88ec2148337d684759f32f175d3c8eaa0e756224915d257b906f10c1b88f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7f651764bc2861eefb953dff3145cbbd6026c496a8f7d40b482ee20aace103bc
    size_bytes: 18476
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7462
    rights_holder: Tom Spreen
    permission: >-
      Fresh Systemless capture from the freely redistributable Breaker 1.5.0
      Macintosh shareware application.
    notes: >-
      796-by-558 content-only Classic 68K gameplay capture showing OG moving across
      the 256-color playfield with Score 66, Status Normal, Ogs 3, Eaties, brick
      Breakers, Runner, and Shield Guy, excluding the Classic Mac menu bar, window chrome, and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/breaker-150.hqx
- https://github.com/benletchford/systemless/issues/7462
---

![Breaker 1.5.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/7f/7f651764bc2861eefb953dff3145cbbd6026c496a8f7d40b482ee20aace103bc.png)

Play **Breaker 1.5.0** (1996), **Tom Spreen's** colorful classic Macintosh 68K
shareware arcade game that blends Centipede and Pac-Man on a constantly
changing playfield. Guide OG around the lawn to eat apple-shaped Eaties, grab
moving letters to spell BREAKER for an OgBurst, collect shields from the Shield
Guy, and dodge brick Breakers, the purple Hitman, and deadly RadZones.

## Controls

- **Arrow keys** or **Keypad `8` / `2` / `4` / `6`** — Move OG up, down, left, or right
- **`Space`** — Stop OG
- **`Command`+`N`** — New Game
- **`Command`+`;`** — Pause Game
- **`Command`+`M`** — Toggle sound
