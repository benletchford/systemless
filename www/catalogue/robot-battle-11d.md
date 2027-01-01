---
id: robot-battle-11d
kind: game
title: "Robot Battle 1.1d"
summary: >-
  Classic 1991 Macintosh programming and arena combat game by Blue Cow Software
  where autonomous robots programmed in RIPPLE scan, maneuver, and duel with
  lasers and missiles.
developer: Toby Smith and Charlie Moylan
publisher: Blue Cow Software
year: 1991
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
    systemless_version: dcbf91d1c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged robobattle11.sit archive
      on Classic 68K. Renders the 1991 Robot Battle title screen, dismisses
      splash on click, opens Battle -> Load Robot 1 to load Kelly and Load
      Robot 2 to load Radar Love ][, starts the battle via Battle -> Start
      Battle, dismisses the shareware reminder dialog, and runs an active
      autonomous duel with radar scanning, laser fire, missile expenditure,
      fuel consumption, and damage progression across 775 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9694
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/robobattle11.sit
    expected_sha256: 269f7c1334ef511af9fafe28d45c7933e2c1af2daf4bec13f746d59607dacc90
    expected_size: 293888
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/robobattle11.sit
    - https://github.com/benletchford/systemless/issues/9694
    license: Shareware
    rights_holder: Blue Cow Software
    permission: >-
      Freely distributed shareware demo version of Robot Battle v1.1 by Blue
      Cow Software through historical Macintosh archives including ftp.funet.fi.
    notes: >-
      Original StuffIt archive robobattle11.sit (293,888 bytes, SHA-256
      269f7c1334ef511af9fafe28d45c7933e2c1af2daf4bec13f746d59607dacc90)
      containing the Classic 68K Macintosh application Robot Battle 1.1d
      (©1991 Blue Cow Software) and bundled sample robots (Kelly, Radar Love
      ][, Sitting Duck).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/robot-battle-11d/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9694
    license: Shareware
    rights_holder: Blue Cow Software
    permission: >-
      Captured from the unchanged robobattle11.sit archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 480x288 screenshot of Robot Battle 1.1d running on Classic
      68K during an active duel between Kelly and Radar Love ][, showing a
      diagonal laser beam across the arena and radar minimap along with weapon,
      fuel, and damage telemetry.
---

![Robot Battle 1.1d gameplay screenshot showing Kelly firing a diagonal laser beam across the arena and radar minimap against Radar Love ][](incoming/robot-battle-11d/screenshot.png)

*Robot Battle* is a classic 1991 Macintosh robot-programming and arena combat
game by **Blue Cow Software** (programmed by **Toby Smith**, concept by
**Toby Smith** and **Charlie Moylan**).

Load two pre-built robots such as **Kelly**, **Radar Love ][**, or **Sitting
Duck** from the **Battle** menu, or write your own autonomous combat scripts,
then choose **Start Battle** to watch them scan, maneuver, and duel with lasers
and missiles.
