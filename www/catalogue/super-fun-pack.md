---
id: super-fun-pack
kind: game
title: "Super Fun Pack"
summary: >-
  Shareware classic Macintosh five-in-one arcade collection featuring
  Slaughter Sport (2D fighting), Astroid (space shooter), Color Tetris,
  Mix'n Match (concentration), and Rabbitron (side-scrolling action) with
  adjustable game speed and background music.
developer: K. Snyder
publisher: K. Snyder
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "SUPER FUN PACK/TGAMES"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: c27b85118
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged super-fun-pack.hqx
      archive on Classic 68K. Boots cleanly to the TGAMES five-game launcher,
      dismisses the name and password prompts, launches Slaughter Sport,
      selects Hexon, and enters active 2D fighting gameplay with both
      fighters, health bars, and arena background across 305 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9656
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/super-fun-pack.hqx
    expected_sha256: 0a7af7293383246a1c4a1baf1354d7ed59b41360f6a4d0c8d25234745b47aea9
    expected_size: 1023463
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/super-fun-pack.hqx
    - https://github.com/benletchford/systemless/issues/9656
    license: Shareware (Info-Mac)
    rights_holder: K. Snyder
    permission: >-
      Shareware submitted by author K. Snyder (Ksnyder267@aol.com) to the
      Info-Mac Archive for public redistribution as the intact archive.
    notes: >-
      Original BinHex-encoded archive super-fun-pack.hqx (1,023,463 bytes,
      SHA-256 0a7af7293383246a1c4a1baf1354d7ed59b41360f6a4d0c8d25234745b47aea9)
      containing the 68K Macintosh application TGAMES (Super Fun Pack).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/super-fun-pack/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9656
    license: Shareware (Info-Mac)
    rights_holder: K. Snyder
    permission: >-
      Captured from the unchanged super-fun-pack.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 450x305 screenshot of Slaughter Sport inside Super Fun Pack
      running on 68K, showing Droid versus Hexon with health bars.
---

![Super Fun Pack gameplay screenshot showing Slaughter Sport with Droid versus Hexon and health bars](incoming/super-fun-pack/screenshot.png)

*Super Fun Pack* (`TGAMES`) is a classic Macintosh shareware five-in-one arcade
collection by **K. Snyder**, bundling **Slaughter Sport** (2D fighting),
**Astroid** (space shooter), **Color Tetris**, **Mix'n Match** (concentration),
and **Rabbitron** (side-scrolling action).

Dismiss the startup name and password prompts to open the five-game launcher,
adjust the speed slider or background music toggle, and click any game button
to play.
