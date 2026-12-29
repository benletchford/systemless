---
id: burglar-11
kind: game
title: Burglar 1.1
summary: >-
  Classic 68K Macintosh Lode Runner-style action-puzzle platformer by Steven
  Frederick Hoover where you gather gold while jumping, climbing, digging, and
  evading enemies across customisable worlds.
developer: Steven Frederick Hoover
publisher: Steven Frederick Hoover
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 2bca3b651
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged burglar-11.hqx archive
      on classic 68K. Loads all bundled data files, renders the level and
      built-in world editor cleanly, starts active gameplay via PLAY and mouse
      click, responds to Right Arrow movement, collects gold (crown count
      0 -> 1, score 5 -> 10), animates enemies across ladders and platforms,
      and handles life loss cleanly across 185 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8921
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/com/burglar-11.hqx
    expected_sha256: 675ab7c445ec45f09d3dbdac5848f42628e6b28756a463751bbe68262a40cc97
    expected_size: 170885
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/com/burglar-11.hqx
    - https://github.com/benletchford/systemless/issues/8921
    license: Freeware (submitted to Info-Mac)
    rights_holder: Steven Frederick Hoover
    permission: >-
      Submitted by the author (Steven Frederick Hoover, hooves@rpi.edu) to the
      Info-Mac archive on 26 February 1994 for public distribution.
    notes: >-
      Original BinHex archive burglar-11.hqx (170,885 bytes, SHA-256
      675ab7c445ec45f09d3dbdac5848f42628e6b28756a463751bbe68262a40cc97),
      containing the 68K Burglar 1.1 application and its world/graphics data
      files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/burglar-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8921
    license: Freeware (submitted to Info-Mac)
    rights_holder: Steven Frederick Hoover
    permission: >-
      Captured from the unchanged burglar-11.hqx archive running in Systemless.
---

![Burglar 1.1 gameplay](incoming/burglar-11/screenshot.png)

**Burglar 1.1** is a classic 68K Macintosh action-puzzle platformer by Steven
Frederick Hoover. Gather gold while jumping, climbing ladders, digging, and
evading enemies, or build your own worlds with the integrated level editor.
