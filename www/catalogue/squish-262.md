---
id: squish-262
kind: game
title: Squish 2.6.2
summary: >-
  Classic Macintosh Lemmings-style puzzle-action game by Henry Smith (Enigma
  Software) where you guide a rubber-gel ball to the exit using blocks, fans, springs,
  teleporters, cannons, and lifts.
developer: Henry Smith
publisher: Enigma Software
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: e5ad71128
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Squish 2.6.2 BinHex archive
      (squish-262.hqx) on Classic 68K. Advances past the Enigma Software splash and Squish
      Demo title screen, selects New Game and Normal difficulty, enters Demo World
      Level 1 ("Welcome to Demo World"), selects and places a spring prop (decrementing
      its count from 10 to 9) while Squish rolls across the playfield, across 945
      frontend ticks (1,545 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7649
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a18adb41a41dda6664cb25e6f539854fa02450edc3f0572f846594611949b315
    size_bytes: 3929549
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/squish-262.hqx
    - https://github.com/benletchford/systemless/issues/7649
    license: Shareware
    rights_holder: Enigma Software (Henry Smith)
    permission: >-
      Shareware demo submitted directly by the author Henry Smith
      (hrsmith@undergrad.math.uwaterloo.ca) to the public Info-Mac archive
      (/info-mac/game/arc/squish-262.hqx) for free public distribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Squish v2.6.2 (Classic 68K),
      world data files, Read Me, and Order Form (3,929,549 bytes, SHA-256
      a18adb41a41dda6664cb25e6f539854fa02450edc3f0572f846594611949b315).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d068c633bac2163a8ba31ca23155f2b7d8a22f6bda630b5f0fc7ed94a867c8c1
    size_bytes: 11695
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7649
    rights_holder: Enigma Software (Henry Smith)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Squish 2.6.2
      Macintosh distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing Squish 2.6.2 Demo
      World Level 1 ("Welcome to Demo World") with a placed spring prop, tool palette,
      and Squish rolling across the floor, excluding the Classic Mac menu bar and host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/squish-262.hqx
- https://github.com/benletchford/systemless/issues/7649
---

![Squish 2.6.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/d0/d068c633bac2163a8ba31ca23155f2b7d8a22f6bda630b5f0fc7ed94a867c8c1.png)

Squish 2.6.2 is a classic Macintosh Lemmings-style puzzle-action game by Henry
Smith (Enigma Software). Guide Squish, a rubber-gel ball with eyes, safely to
each level's exit by placing blocks, fans, springs, teleporters, cannons, and
lifts in real time.
