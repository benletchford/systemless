---
id: galaxus
kind: game
title: Galaxus 1.0.5
summary: >-
  Classic Macintosh 68K and PowerPC shareware vertical-scrolling space
  shoot-'em-up by Algomedia Software (Martin Christen) featuring bitmap scrolling, MOD music,
  configurable ship upgrades, and multi-planet missions.
developer: Algomedia Software (Martin Christen)
publisher: Algomedia Software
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
    systemless_version: e627a82c4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Galaxus 1.0.5 BinHex/StuffIt
      archive (G A L A X U S  (1.0.5) /Galaxus (FAT) 1.0.5) on PowerPC at 640x480.
      Switches to 256 Colors, dismisses the shareware notice into the main menu, creates a
      New Pilot, selects Mission 1 (Planet Pyro III) from the Mission Computer, launches
      past the mission briefing, and flies/fires plasma shots over scrolling asteroid
      terrain with Score, Gold, F1-F6 crystal, and Shield HUD intact across 854 frontend
      ticks (854 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7476
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: e627a82c4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Galaxus 1.0.5 BinHex/StuffIt
      archive (G A L A X U S  (1.0.5) /Galaxus (FAT) 1.0.5) on Classic 68K at 640x480.
      Boots directly in 256 colors, dismisses the shareware notice, creates a New Pilot,
      selects Mission 1 (Planet Pyro III), launches past the mission briefing, and
      flies/fires plasma shots over scrolling asteroid terrain with hazards and HUD intact
      across 730 frontend ticks (1330 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7476
runtime:
  executable_path: G A L A X U S  (1.0.5) /Galaxus (FAT) 1.0.5
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5837874702f7ef1e768f6162e4a6b25a5f7419c70f0fa11660ef17d1a1a1eed1
    size_bytes: 2305447
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/galaxus-105.hqx
    - https://github.com/benletchford/systemless/issues/7476
    license: Shareware
    rights_holder: Algomedia Software (Martin Christen)
    permission: "Author-submitted shareware in the original Info-Mac distribution (galaxus-105.hqx, From: Martin Christen <christen@algomedia.com>, Subject: Galaxus 1.0.5 - shoot'em'up game with scrolling graphics)."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the FAT 68K/PowerPC Galaxus
      1.0.5 application (2,305,447 bytes, SHA-256
      5837874702f7ef1e768f6162e4a6b25a5f7419c70f0fa11660ef17d1a1a1eed1).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ee13d87719a41f3a6f4639a2376167d4067aa9ae87eee40657d42aae0fe9ead6
    size_bytes: 113326
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7476
    rights_holder: Algomedia Software (Martin Christen)
    permission: >-
      Fresh Systemless capture from the freely redistributable Galaxus 1.0.5
      Macintosh shareware application.
    notes: >-
      640-by-480 content-only gameplay capture showing the R4000 fighter firing
      plasma shots over scrolling asteroid terrain in Mission 1 (Pyro III) with the Score,
      Gold, F1-F6 crystal power-ups, and Shield HUD visible and no Classic Mac menu bar
      or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/galaxus-105.hqx
- https://github.com/benletchford/systemless/issues/7476
---

![Galaxus 1.0.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/ee/ee13d87719a41f3a6f4639a2376167d4067aa9ae87eee40657d42aae0fe9ead6.png)

Play **Galaxus 1.0.5** (1996), **Algomedia Software's** classic Macintosh 68K
and PowerPC shareware vertical-scrolling space shoot-'em-up by Martin Christen.
Pilot your R4000 fighter across planetary missions, blast incoming enemy fleets
and asteroids, collect colored crystals for lasers, super fire, velocity, and
shields, and spend mission gold between sorties on ship upgrades. The
unregistered shareware edition includes the first three missions (Pyro III,
Almak, and Draco).

## Controls

- **Arrow keys** (or numpad `2`/`4`/`6`/`8`) — Fly ship
- **`D`** or **`Shift`** — Fire weapon (`A` toggles auto-fire)
- **`F1`–`F6`** (or `1`–`6`) — Activate crystal power-ups
- **`Main Screen -> New Pilot -> Mission Computer -> Pyro III -> Ok! Action!`** — Start Mission 1
