---
id: vector-2-5
kind: game
title: Vector 2.5
summary: >-
  Classic 68K Macintosh 3D wireframe landscape exploration game by Tom Barbalet
  generating a procedural vector world of hills, buildings, water, and stick trees.
developer: Tom Barbalet
publisher: Tom Barbalet
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: c91545271
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged vector-25.hqx archive on
      68K at 512x342. Completes procedural vector landscape generation and
      responds to live keyboard camera movement and rotation across 340 frontend
      ticks (940 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8395
runtime:
  executable_path: vect_250 folder/Vector 2.5
  screen_size:
  - 512
  - 342
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/vector-25.hqx
    expected_sha256: 2a176e19115bb5152fb0a276a3b9dd1554e0b2ca389566d8d0363d952e263e6c
    expected_size: 7475
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/vector-25.hqx
    - https://github.com/benletchford/systemless/issues/8395
    license: Freeware
    rights_holder: Tom Barbalet
    permission: "Author-submitted classic Macintosh freeware game (From: Tom Barbalet, zjd107@rsphy1.anu.edu.au, 10 Jul 1995) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive vector-25.hqx (7,475 bytes,
      SHA-256 2a176e19115bb5152fb0a276a3b9dd1554e0b2ca389566d8d0363d952e263e6c)
      containing the 68K application vect_250 folder/Vector 2.5.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/vector-2-5/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8395
    license: Freeware
    rights_holder: Tom Barbalet
    permission: >-
      Fresh Systemless capture from the freely redistributable Vector 2.5
      Info-Mac distribution.
    notes: >-
      68K 512x342 content-only gameplay capture of Vector 2.5 showing the
      procedural 3D wireframe terrain mesh, building, stick trees, and altitude
      indicator after camera rotation and movement.
---

![Vector 2.5 gameplay](incoming/vector-2-5/gameplay.png)

**Vector 2.5** is a compact 8 KB classic 68K Macintosh 3D wireframe landscape
exploration game by **Tom Barbalet**.

Explore a procedurally generated ~300×300 vector world featuring hills,
buildings, water, and stick trees, revealing more of the map as you travel.
