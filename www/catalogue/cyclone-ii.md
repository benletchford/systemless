---
id: cyclone-ii
kind: game
title: Cyclone II 1.0.2
summary: >-
  Classic Macintosh 68K and PowerPC shareware space shoot-em-up by High Risk
  Ventures, Inc. updating Star Castle with full-color starfield backgrounds, powerups,
  rotating shield rings, and four-channel digital sound.
developer: High Risk Ventures, Inc.
publisher: High Risk Ventures, Inc.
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
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 230a9b964
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Cyclone II 1.0.2 BinHex/StuffIt
      archive (Cyclone II ƒ/Cyclone II) on PowerPC. Renders the High Risk Ventures
      splash screen, dismisses on click, dismisses the Registration dialog via Not Yet
      into the main menu, starts Level 1, renders the 256-color galaxy starfield, HUD,
      rotating 3-ring shield, enemy base, and FireHawk 6000 ship, and responds to Z
      (rotate), Command (thrust), and Option (fire), destroying an outer shield segment and
      incrementing Score from 0 to 10 across 565 frontend ticks (565 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7464
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 230a9b964
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cyclone II 1.0.2 BinHex/StuffIt
      archive (Cyclone II ƒ/Cyclone II) on Classic 68K. Renders the splash,
      Registration dialog, main menu, and Level 1 256-color playfield, and responds to Z
      (rotate), Command (thrust), and Option (fire), destroying an outer shield segment and
      incrementing Score from 0 to 10 across 565 frontend ticks (1165 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7464
runtime:
  executable_path: Cyclone II ƒ/Cyclone II
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 307fa96094253260335e6b3e7859d1b33fa1a256eeaa4d9bab14b7af8609d273
    size_bytes: 1696560
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cyclone-ii-102.hqx
    - https://github.com/benletchford/systemless/issues/7464
    license: Shareware
    rights_holder: High Risk Ventures, Inc.
    permission: "Author-submitted shareware in the original Info-Mac distribution (cyclone-ii-102.hqx, From: highrisk@best.com, Subject: Cyclone II 1.0.2; shoot-em-up space game)."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat-binary 68K and
      PowerPC Cyclone II 1.0.2 application (1,696,560 bytes, SHA-256
      307fa96094253260335e6b3e7859d1b33fa1a256eeaa4d9bab14b7af8609d273).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b25e6cacfdffd4d04a45c26f41a9689ec4c8ccf44286dbc58883bbc7e0fc69a9
    size_bytes: 66383
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7464
    rights_holder: High Risk Ventures, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Cyclone II 1.0.2
      Macintosh shareware application.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing the FireHawk 6000
      blasting a segment out of the outer red shield ring on Level 1 with Score 10, Bonus
      2890, and Ships 3, excluding the Classic Mac menu bar, window chrome, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cyclone-ii-102.hqx
- https://github.com/benletchford/systemless/issues/7464
---

![Cyclone II 1.0.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/b2/b25e6cacfdffd4d04a45c26f41a9689ec4c8ccf44286dbc58883bbc7e0fc69a9.png)

Play **Cyclone II 1.0.2** (1996), **High Risk Ventures, Inc.'s** classic
Macintosh 68K and PowerPC shareware space shoot-em-up. Built as the sequel to
their Star Castle homage *Cyclone*, you pilot the FireHawk 6000 against an
enemy base protected by three rotating segmented shield rings and guided mines,
blasting openings through the rings to destroy the core across three difficulty
levels with full-color starfield backgrounds and four-channel digital sound.

## Controls

- **`Z` / `X`** — Rotate ship left / right
- **`Command`** — Thrust
- **`Option`** — Fire
- **`Tab`** — Pause game
- **`Q`** — Quit game
- **`[` / `]`** — Volume down / up
