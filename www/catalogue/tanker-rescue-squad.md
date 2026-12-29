---
id: tanker-rescue-squad
kind: game
title: "Tanker Rescue Squad"
summary: >-
  2001 classic Macintosh 68K freeware educational navigation game by Gary Smith
  where you plot headings and metric distances to guide a rescue ship around
  geometric islands to reach a foundering oil tanker in time.
developer: "Gary Smith"
publisher: "Gary Smith"
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: fbe06bed4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Tanker Rescue Squad
      BinHex archive (Tanker Rescue Squad) on Classic 68K. Boots cleanly past
      the splash screen into Mission 1 with the Mission briefing window, closes
      the Mission briefing window, adjusts Heading (0° to 80°) and Distance
      (5 km to 5.2 km) via the Increase controls, and executes a move with Go
      across 450 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9433
runtime:
  executable_path: "Tanker Rescue Squad"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/tanker-rescue-squad.hqx
    expected_sha256: 6fd5dafec45570c72f8b65cf5337756955200b5c1759453d5022185adb3f5fb0
    expected_size: 150086
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/tanker-rescue-squad.hqx
    - https://github.com/benletchford/systemless/issues/9433
    license: Freeware
    rights_holder: "Gary Smith"
    permission: >-
      Freely redistributable classic Macintosh freeware submitted directly by
      the author Gary Smith (blevins_smith@email.msn.com) to the Info-Mac
      archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Tanker Rescue Squad (150,086 bytes,
      SHA-256 6fd5dafec45570c72f8b65cf5337756955200b5c1759453d5022185adb3f5fb0).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/tanker-rescue-squad/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9433
    rights_holder: "Gary Smith"
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Tanker Rescue Squad classic Macintosh application.
    notes: >-
      Content-only 500x300 gameplay capture of Tanker Rescue Squad on Classic
      68K showing the geometric islands map, red rescue ship marker, Locate
      Distress Signal button, Heading (80°), Distance (5 km), and Go button,
      with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/tanker-rescue-squad.hqx
- https://github.com/benletchford/systemless/issues/9433
---

![Tanker Rescue Squad gameplay](incoming/tanker-rescue-squad/screenshot.png)

Chart your course around geometric islands in **Tanker Rescue Squad** (2001), a
classic Macintosh 68K freeware educational navigation game by **Gary Smith**.
Read the mission briefing, plot compass headings and metric distances, and
guide your rescue ship to the foundering oil tanker before you run out of
moves.

## How to Play

- Read the **Mission** briefing window to learn your starting location and the
  tanker's position, then close the briefing window.
- Use the **Increase** and **Decrease** buttons to set your **Heading** (in
  degrees) and **Distance** (in kilometers).
- Click **Go** to sail your rescue ship on the plotted course, or click **Locate
  Distress Signal** for a bearing check.
