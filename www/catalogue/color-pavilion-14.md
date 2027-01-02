---
id: color-pavilion-14
kind: game
title: "Color Pavilion 1.4"
summary: >-
  Classic Macintosh illustrated text adventure by Louise "Lucy" Hope where you
  wander lost in a forest and discover a gingerbread cottage full of puzzles.
developer: Louise "Lucy" Hope
publisher: Louise "Lucy" Hope
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 1c1d29e87
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cpav-1.hqx BinHex archive
      on Classic 68K (executable Pavilion 1.4 ƒ/Color Pavilion). Verified
      startup into the illustrated forest scene, preferences creation,
      interactive parser commands (LOOK, NORTH, EAST, SOUTH, WEST), and
      triggering the guardian unicorn encounter with updated PICT artwork and
      dialogue across 264 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9856
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cpav-1.hqx
    expected_sha256: ac844ca47951f7f06e36cc233af76e7ccba10c2270f77ceeee2e30e6d32ac191
    expected_size: 403067
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cpav-1.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/00game-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9856
    license: Shareware
    rights_holder: Louise "Lucy" Hope
    permission: >-
      Freely redistributable shareware submitted directly by author Louise
      "Lucy" Hope (Lucy24@aol.com) to the public Info-Mac Macintosh games
      archive (info-mac/game/cpav-1.hqx).
    notes: >-
      Original BinHex archive cpav-1.hqx (403,067 bytes, SHA-256
      ac844ca47951f7f06e36cc233af76e7ccba10c2270f77ceeee2e30e6d32ac191)
      containing the Classic 68K Color Pavilion 1.4 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/color-pavilion-14/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9856
    license: Shareware
    rights_holder: Louise "Lucy" Hope
    permission: >-
      Captured from the unchanged cpav-1.hqx archive running in Systemless on
      Classic 68K.
    notes: >-
      572-by-340 content-only screenshot of Color Pavilion 1.4 running on
      Classic 68K, showing the illustrated forest scene with the guardian
      unicorn and interactive text adventure log.
---

![Color Pavilion 1.4 gameplay screenshot showing the illustrated forest scene with the guardian unicorn and interactive text adventure log](incoming/color-pavilion-14/screenshot.png)

*Color Pavilion 1.4* is a Classic Macintosh illustrated text adventure by
Louise "Lucy" Hope. Off on another adventure and not paying attention to the
paths, you find yourself lost in the forest near a little gingerbread cottage.

Type classic interactive fiction commands such as **LOOK**, **NORTH**,
**SOUTH**, **EAST**, and **WEST** (or use the **Commands** and **Inventory**
menus) to explore the woods, converse with the guardian unicorn, and uncover
the cottage's secrets.
