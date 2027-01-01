---
id: billiard-parlour
kind: game
title: "Billiard Parlour"
summary: >-
  Classic 1985 Macintosh billiards and pool physics simulation developed at Reed
  College in Rascal, featuring Carom Billiards, Straight Pool, Eight Ball, Nine
  Ball, Snooker, English spin control, and shot magnification.
developer: Richard Crandall, Scott Gillespie, and S. Lew
publisher: The Reed Institute
year: 1985
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
runtime:
  executable_path: "Billiards"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 53f152a8c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged billiards.sit archive on
      Classic 68K. Renders the 1985 Rascal Billiard Parlour title screen and
      animated intro, transitions to the billiards table, opens the Game menu
      to select Eight Ball with a racked 15-ball pyramid, accepts mouse-drag
      aiming from the cue ball, and executes a full break shot scattering all
      15 numbered balls across the table with zero budget-exhausted frames
      across 995 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9690
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/billiards.sit
    expected_sha256: de2330839233a04ed6ce994194a1a9de565629dfcf50d9305880f6a5814d5856
    expected_size: 55936
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/billiards.sit
    - https://github.com/benletchford/systemless/issues/9690
    license: Public Domain
    rights_holder: The Reed Institute
    permission: >-
      Distributed freely as early Macintosh public domain software through
      historical Macintosh archives including ftp.funet.fi and Info-Mac.
    notes: >-
      Original StuffIt archive billiards.sit (55,936 bytes, SHA-256
      de2330839233a04ed6ce994194a1a9de565629dfcf50d9305880f6a5814d5856)
      containing the Classic 68K Macintosh application Billiards (©1985 The
      Reed Institute).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/billiard-parlour/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9690
    license: Public Domain
    rights_holder: The Reed Institute
    permission: >-
      Captured from the unchanged billiards.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 501x297 screenshot of Billiard Parlour running on Classic
      68K in Eight Ball mode after the break shot, showing the six-pocket
      table, scattered numbered balls, English spin slider, and score counter.
---

![Billiard Parlour gameplay screenshot in Eight Ball mode after the break shot, showing the six-pocket table, scattered numbered balls, and English spin slider](incoming/billiard-parlour/screenshot.png)

*Billiard Parlour* (*Rascal Billiard Parlour*) is a classic 1985 Macintosh
billiards and pool simulation developed at **Reed College** (**The Reed
Institute**) by **Richard Crandall**, **Scott Gillespie**, and **S. Lew** using
the **Rascal** real-time Pascal compiler.

Choose from **Billiards**, **Straight Pool**, **Eight Ball**, **Nine Ball**,
**Snooker**, **Slop**, and **Lag** from the **Game** menu, drag from the cue
ball to aim and set shot power, and use the top slider to apply English spin.
