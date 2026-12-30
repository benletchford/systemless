---
id: sim-cinema-deluxe-25
kind: game
title: "Sim Cinema Deluxe 2.5"
summary: >-
  Classic 1999 PowerPC Macintosh Hollywood movie studio simulation by Shannon
  Schroeder where you found a production company, greenlight films, negotiate
  with distributors, hire cast and crew, and chase the all-time box office list.
developer: "Shannon Schroeder"
publisher: "Shannon Schroeder"
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 339510716
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (simcinemad-25.hqx) on PowerPC. Boots cleanly to the splash screen and
      main studio window, creates a new production company on clicking New, and
      walks through the New Movie, Content rating, and Distributor negotiation
      dialogs with zero budget-exhausted frames across 424 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9566
runtime:
  executable_path: "Sim Cinema Deluxe 2.5 Installer/Sim Cinema Deluxe v2.5 PPC ƒ/Sim Cinema Deluxe v2.5 PPC"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/simcinemad-25.hqx
    expected_sha256: f9011eafcffafd30c8ba3e5d17c214a6a7dceb2bd9ffa3af2c0f5ca2e75d9e9e
    expected_size: 1405698
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/simcinemad-25.hqx
    - https://github.com/benletchford/systemless/issues/9566
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "Shannon Schroeder"
    permission: >-
      Shareware release distributed by author Shannon Schroeder through the
      Info-Mac Archive (/info-mac/game/simcinemad-25.hqx).
    notes: >-
      Original BinHex archive simcinemad-25.hqx (1,405,698 bytes, SHA-256
      f9011eafcffafd30c8ba3e5d17c214a6a7dceb2bd9ffa3af2c0f5ca2e75d9e9e),
      containing the PowerPC Sim Cinema Deluxe v2.5 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sim-cinema-deluxe-25/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9566
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "Shannon Schroeder"
    permission: >-
      Fresh Systemless capture from the unchanged simcinemad-25.hqx archive.
    notes: >-
      Content-only capture of Sim Cinema Deluxe 2.5 on PowerPC showing a newly
      created production company negotiating with movie distributors.
---

![Sim Cinema Deluxe 2.5 gameplay screenshot showing a production company negotiating with movie distributors](incoming/sim-cinema-deluxe-25/screenshot.png)

*Sim Cinema Deluxe 2.5* (1999) is a classic PowerPC Macintosh Hollywood studio
simulation by Shannon Schroeder. You start your own production company, choose
genres and ratings, pitch projects to major distributors, cast directors and
actors, and compete to top the all-time box office chart.

## Controls

- Click the splash screen to open the main window, then click **New** to create
  a production company.
- Use the company window toolbar (**New**, **Info**, **Save**) and the **Game**
  menu (**Editor**, **Main Menu**, **Company**, **Movie**, **Box Office**) to
  manage productions and cast/crew.
