---
id: key-mash
kind: game
title: "KeyMash V1R1M1"
summary: >-
  1997 classic 68K Macintosh freeware interactive toy by Scott Taggart that
  draws colorful random geometric shapes and plays sounds in response to
  keyboard presses and mouse clicks.
developer: "Scott Taggart"
publisher: "Scott Taggart"
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 049e02d21
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (key-mash.hqx, KeyMash V1R1M1) on Classic 68K at 800x600. Boots cleanly
      into the KeyMash 01 window, loads all 15 snd resources, and draws
      colorful geometric shapes in response to keyboard presses and mouse
      clicks with zero budget-exhausted frames across 252 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9480
runtime:
  executable_path: "KeyMash V1R1M1"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/key-mash.hqx
    expected_sha256: 34709e7cb87dcce6d98eb142dc3c629f45b29596f3e1c4df342ff37d020756c2
    expected_size: 66558
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/key-mash.hqx
    - https://github.com/benletchford/systemless/issues/9480
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Scott Taggart"
    permission: >-
      Author-submitted freeware (From: taggart@outdoingit.com) distributed via
      the Info-Mac Archive (/info-mac/game/key-mash.hqx) with explicit
      redistribution grant: "KeyMash is a mac freeware program... Distribute
      freely."
    notes: >-
      Original BinHex archive key-mash.hqx (66,558 bytes, SHA-256
      34709e7cb87dcce6d98eb142dc3c629f45b29596f3e1c4df342ff37d020756c2),
      containing the Classic 68K KeyMash V1R1M1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/key-mash/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9480
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Scott Taggart"
    permission: >-
      Fresh Systemless capture from the unchanged key-mash.hqx archive.
    notes: >-
      524x555 content-only 68K gameplay capture showing colorful geometric
      shapes drawn in response to keyboard and mouse input.
---

![KeyMash V1R1M1 gameplay](incoming/key-mash/screenshot.png)

**KeyMash V1R1M1** is a 1997 classic 68K Macintosh freeware interactive toy
written by Scott Taggart.

Press any key on the keyboard or click the mouse to fill the canvas with
colorful random shapes and sound effects. After a configurable period of
inactivity, KeyMash automatically begins drawing shapes and playing sounds on
its own.
