---
id: moonvasion-demo
kind: game
title: Moonvasion Demo
summary: >-
  Classic 16-color Macintosh Defender-style side-scrolling arcade shooter by
  William Homer Waits. Defend Moonbase Alpha and its astronauts across three playable
  demo rounds.
developer: William Homer Waits
publisher: William Homer Waits
year: 1993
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
    systemless_version: 0887ef22c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Moonvasion Demo BinHex archive
      (MoonDEMO Folder/MoonDEMO) on Classic 68K at 640x480 in 4-bit color. Opens File
      -> New Game into Moonbase Alpha gameplay, renders the player ship, terrain,
      astronaut, alien attackers, radar, and HUD, and advances score across 435 frontend
      ticks (992 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7511
runtime:
  executable_path: MoonDEMO Folder/MoonDEMO
  screen_depth: 4
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 48d812c857f9abd2fe4c75f7b63926679a2f21f2a4a4b7c230cb745ff5a7483c
    size_bytes: 142584
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/moonvasion-demo.hqx
    - https://github.com/benletchford/systemless/issues/7511
    license: Demo
    rights_holder: William Homer Waits
    permission: >-
      Freely redistributable shareware demo submitted directly to the Info-Mac
      Stanford archives by the author, William Homer Waits, covering the first three rounds.
    notes: >-
      Original BinHex archive containing MoonDEMO Folder/MoonDEMO (142,584 bytes,
      SHA-256 48d812c857f9abd2fe4c75f7b63926679a2f21f2a4a4b7c230cb745ff5a7483c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b1039402834702db171125d9b1cd33e06535629a6ac7983e896be90d4148f964
    size_bytes: 11737
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7511
    rights_holder: William Homer Waits
    permission: >-
      Fresh Systemless capture from the freely redistributable Moonvasion Demo
      Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Moonvasion Demo on Moonbase Alpha
      showing the player ship, alien saucer, enemy fire, lunar terrain, astronaut,
      radar, and HUD, with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/moonvasion-demo.hqx
- https://github.com/benletchford/systemless/issues/7511
---

![Moonvasion Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/b1/b1039402834702db171125d9b1cd33e06535629a6ac7983e896be90d4148f964.png)

Play **Moonvasion Demo** (1993), a classic 16-color Macintosh Defender-style
side-scrolling arcade shooter by **William Homer Waits** (author of *Bpeede*).
Patrol the lunar surface above Moonbase Alpha, fend off Seekers, Lifters,
Mutants, Droppers, Clusters, and Dweebs, and protect the astronauts on the
ground across three playable demo rounds.

## Controls

- **File → New Game (`⌘N`)** — Start a new game
- **File → Set Keys… (`⌘K`)** — Configure custom keyboard controls
- **File → Info… (`⌘I`)** — View enemy point values and scoring guide
- **`+` / `-`** — Adjust game speed
- **`⌘P`** — Pause / resume
