---
id: core
kind: game
title: Core! 1.00
summary: >-
  Classic 1990 Macintosh Core War and Redcode development environment by Jon
  Newman where competing assembly-like programs battle for control of shared
  core memory.
developer: Jon Newman
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: c530c4e9d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged core100.sit archive on
      Classic 68K. Verified boot to the Core memory arena, About Core! v1.00
      dialog, File -> Open Fighter on Battle Programs/Standard/dwarf and imp,
      War -> Load From Window loading BLACK ("dwarf") and WHITE ("imp") into
      core memory, and War -> Fight executing live Core War cycles across 901
      frontend ticks through the 10,000-cycle "timer expired" dialog with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9749
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/core100.sit
    expected_sha256: 5cdc5ea19929a46203f70dbf2e5b7fbb8152d02127e47db852a3cd46c949dbee
    expected_size: 143980
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/core100.sit
    - https://github.com/benletchford/systemless/issues/9749
    license: Shareware
    rights_holder: Jon Newman
    permission: >-
      Shareware distribution as stated in the About Core! v1.00 dialog
      ("© Copyright (C) 1990 Jon Newman", "Commercial distribution prohibited
      without prior express written consent of the author", "Core! -- a Redcode
      development system for the Macintosh", "release version 1.00 4/28/90",
      "ShareWare fees: Just Registration: US$14"), freely archived on
      ftp.funet.fi.
    notes: >-
      Original StuffIt archive core100.sit (143,980 bytes, SHA-256
      5cdc5ea19929a46203f70dbf2e5b7fbb8152d02127e47db852a3cd46c949dbee)
      containing the Classic 68K Macintosh application Core! 1.00 and bundled
      Redcode battle programs by Jon Newman.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/core/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9749
    license: Shareware
    rights_holder: Jon Newman
    permission: >-
      Captured from the unchanged core100.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Core! 1.00 running on Classic 68K showing a
      live Core War battle between BLACK ("dwarf") and WHITE ("imp") alongside
      their Redcode source windows and the core memory grid.
---

![Core! 1.00 gameplay screenshot showing a live dwarf vs imp Core War battle](incoming/core/screenshot.png)

*Core!* (v1.00, 1990) is a classic Macintosh Core War simulator and Redcode
development system by Jon Newman, bundled with classic battle programs
including `dwarf`, `imp`, `gemini`, `vampire`, and tournament entries from
1987–1988. Open fighters with **File → Open Fighter**, load them into memory
with **War → Load From Window**, and choose **War → Fight** to watch them
battle across the shared core memory grid.
