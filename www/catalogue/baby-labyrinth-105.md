---
id: baby-labyrinth-105
kind: game
title: BabyLabyrinth 1.0.5+
summary: >-
  Classic Macintosh monochrome labyrinth game for young children where animated
  characters walk through mazes collecting cakes, ice cream, and toys.
developer: Simone Bettini
publisher: Simone Bettini
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 330c0a64a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged baby-labyrinth-105-plus.hqx
      archive on Classic 68K at 800x600. Boots cleanly to the Marian labyrinth window and
      responds to arrow key movement (Up and Right) across 290 frontend ticks (890
      guest ticks) with zero budget-exhausted frames, animating the character through the
      maze.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8421
runtime:
  executable_path: BabyLabyrinth 1.05+ f/BabyLabyrinth 1.0.5
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 6847483b0e2fc56ef249a83be7d3250825bc8a7023a9a3a61123146a483bd16a
    size_bytes: 2028473
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/baby-labyrinth-105-plus.hqx
    - https://github.com/benletchford/systemless/issues/8421
    license: Freeware
    rights_holder: Simone Bettini
    permission: >-
      Classic Macintosh freeware labyrinth game (BabyLabyrinth 1.0.5+ by Simone
      Bettini) submitted directly by the author to the Info-Mac Archive for free
      distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive baby-labyrinth-105-plus.hqx (2,028,473
      bytes, SHA-256 6847483b0e2fc56ef249a83be7d3250825bc8a7023a9a3a61123146a483bd16a)
      containing the Classic 68K application BabyLabyrinth 1.05+ f/BabyLabyrinth 1.0.5
      and bundled animation sets.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ae152ba89fbf92f6f8526d7d36bee21cf7d7d6ac15fd8dc0f11f17fb3f13d97b
    size_bytes: 14063
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8421
    license: Freeware
    rights_holder: Simone Bettini
    permission: >-
      Captured from the unchanged baby-labyrinth-105-plus.hqx archive running in
      Systemless.
---

![BabyLabyrinth 1.0.5+ gameplay](https://assets.systemless.org/catalogue/media/sha256/ae/ae152ba89fbf92f6f8526d7d36bee21cf7d7d6ac15fd8dc0f11f17fb3f13d97b.png)

**BabyLabyrinth 1.0.5+** is a Classic Macintosh monochrome maze game by Simone
Bettini designed for young children. Guide animated characters through simple
labyrinths using the arrow keys to collect popsicles, ice cream, cakes, and toys
with no timers, enemies, or violence.
