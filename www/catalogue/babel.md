---
id: babel
kind: game
title: Babel 3.1
summary: >-
  Acclaimed classic Macintosh interactive fiction mystery by Ian Finley, packaged
  as a standalone fat binary with MaxTADS 1.1.5 by Andrew Plotkin.
developer: Ian Finley
publisher: Illuminated Design
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 53b74dbbf
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged babel.hqx archive on PowerPC at
      800x600. Boots into North End (0/0), executes x device, inventory, and south
      into North Hall (0/3) across 400 frontend ticks (400 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8369
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 53b74dbbf
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged babel.hqx archive on Classic
      68K at 800x600. Boots into North End (0/0), executes x device, inventory, and south
      into North Hall (0/3) across 400 frontend ticks (1,000 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8369
runtime:
  executable_path: Babel
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 906fc5cc6ef8aee6cc1bf2e6bbd74befe148af07a572c56cc733568b30eb9edd
    size_bytes: 726914
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/babel.hqx
    - https://github.com/benletchford/systemless/issues/8369
    license: Shareware
    rights_holder: Ian Finley
    permission: "Author-submitted classic Macintosh shareware distributed via the Info-Mac Archive (packaged by Andrew Plotkin). Submission header explicitly states: \"This game is share-ware. Which means you get the game, in all its glory, free off the Internet.\""
    notes: >-
      Original BinHex-encoded archive babel.hqx (726,914 bytes, SHA-256
      906fc5cc6ef8aee6cc1bf2e6bbd74befe148af07a572c56cc733568b30eb9edd) containing the standalone
      fat (PowerPC and 68K) executable Babel.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: cc3ee38a63a9cc240c8b0f1e966fb87021ec261fe73377910f2903b0a4801cbd
    size_bytes: 8785
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8369
    license: Shareware
    rights_holder: Ian Finley
    permission: >-
      Fresh Systemless capture from the freely redistributable Babel 3.1 Info-Mac
      shareware distribution.
    notes: >-
      PowerPC 465x501 content-only gameplay capture of Babel 3.1 showing the opening
      hall, x device, inventory, and movement south into North Hall.
---

![Babel 3.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/cc/cc3ee38a63a9cc240c8b0f1e966fb87021ec261fe73377910f2903b0a4801cbd.png)

**Babel** (Release 3.1) is an acclaimed interactive fiction mystery by **Ian
Finley**, packaged for classic Macintosh as a standalone fat binary with
**MaxTADS 1.1.5** by **Andrew Plotkin**.

You wake up cold and disoriented inside a darkened Arctic facility at latitude
74 with only fragments of memory. Explore the station, examine its strange
devices, and piece together what happened using classic text-adventure
commands.
