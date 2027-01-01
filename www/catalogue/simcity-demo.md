---
id: simcity-demo
kind: game
title: "SimCity Demo 1.0"
summary: >-
  Classic 1989 Macintosh 68K city-building simulation demo by Will Wright and
  Maxis Software where players zone, power, connect, and manage a living city
  in crisp 1-bit monochrome.
developer: Will Wright
publisher: Maxis Software
year: 1989
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
runtime:
  screen_depth: 1
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 1a845aed6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged simcitydemo.sit StuffIt
      archive on Classic 68K with 1-bit screen depth. Verified startup into the
      1944 Jan demo city with both the SimCity editor window and City Map:
      Comprehensive window open, Apple -> About dialog displaying the Maxis
      Software credits and freely redistributable demo notice, bringing the
      SimCity editor window to front, selecting the Residential Zone tool, and
      interacting with the city map across 370 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9797
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/simcitydemo.sit
    expected_sha256: b74b37b1153f96d8bc8424c4554bf4d34a183f443eccb03317b62a6dd22f66ad
    expected_size: 225280
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/simcitydemo.sit
    - https://github.com/benletchford/systemless/issues/9797
    license: Freeware
    rights_holder: Maxis Software
    permission: >-
      Official Demonstration Version by Maxis Software whose built-in About
      dialog explicitly states "Demo Version - Freely Redistributable".
    notes: >-
      Original StuffIt archive simcitydemo.sit (225,280 bytes, SHA-256
      b74b37b1153f96d8bc8424c4554bf4d34a183f443eccb03317b62a6dd22f66ad)
      containing the 1989 1-bit Macintosh 68K SimCity Demo application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/simcity-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9797
    license: Freeware
    rights_holder: Maxis Software
    permission: >-
      Captured from the unchanged simcitydemo.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      480-by-312 content-only screenshot of SimCity Demo 1.0 running on Classic
      68K in 1-bit monochrome, showing the main SimCity editor window with
      toolbar, funds, date, and city map.
---

![SimCity Demo 1.0 gameplay screenshot showing the 1-bit monochrome SimCity editor window with toolbar and city map](incoming/simcity-demo/screenshot.png)

*SimCity Demo 1.0* is the 1989 Classic 68K Macintosh demonstration version of
Will Wright and Maxis Software's landmark city-building simulation. Players
zone residential, commercial, and industrial areas, lay roads and power lines,
and manage a growing metropolis in crisp 1-bit monochrome.
