---
id: leprechaun-demo
kind: game
title: "Leprechaun Demo 2.0"
summary: >-
  Classic 1989 Macintosh 68K color platformer and puzzle game demo by Shodan
  where you guide a leprechaun across whimsical stages to collect pots of gold
  while evading dragons, orbs, and critters.
developer: Shodan
publisher: Shodan
year: 1989
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 16b0fb64b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged leprechaundemo.sit
      StuffIt archive on Classic 68K. Verified animated Critter Smitter
      demonstration, Apple -> About dialog, File and Game menus, starting a new
      game via File -> New Game, unpausing Leprechaun Tutorial into Play mode,
      and guiding the leprechaun across the platform toward the pot of gold
      with live enemy movement across 220 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9793
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/leprechaundemo.sit
    expected_sha256: 36e6ea3407c5dd7d6fefe13204527122e5294e801ec5147f62d0e95416afef48
    expected_size: 317440
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/leprechaundemo.sit
    - https://github.com/benletchford/systemless/issues/9793
    license: Freeware
    rights_holder: Shodan
    permission: >-
      Official Dealer Demo Release version 2.0 by Shodan distributed through
      classic Macintosh demo archives.
    notes: >-
      Original StuffIt archive leprechaundemo.sit (317,440 bytes, SHA-256
      36e6ea3407c5dd7d6fefe13204527122e5294e801ec5147f62d0e95416afef48)
      containing Leprechaun Dealer Demo Release version 2.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/leprechaun-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9793
    license: Freeware
    rights_holder: Shodan
    permission: >-
      Captured from the unchanged leprechaundemo.sit archive running in
      Systemless on Classic 68K.
    notes: >-
      504-by-308 content-only screenshot of Leprechaun Demo 2.0 running on
      Classic 68K in Play mode on Leprechaun Tutorial, showing the leprechaun
      approaching the pot of gold with animated creatures below.
---

![Leprechaun Demo 2.0 gameplay screenshot showing the leprechaun approaching the pot of gold in Leprechaun Tutorial](incoming/leprechaun-demo/screenshot.png)

*Leprechaun Demo 2.0* is the 1989 Classic 68K Macintosh Dealer Demo Release of
Shodan's colorful platformer and puzzle game. Players guide a leprechaun across
hazard-filled stages—including the *Leprechaun Tutorial* and *Critter Smitter*
demonstration—to gather pots of gold and reach the rainbow while dodging
dragons, bouncing orbs, and wandering critters.
