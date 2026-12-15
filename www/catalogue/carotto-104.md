---
id: carotto-104
kind: game
title: Carotto 1.0.4
summary: >-
  Classic Macintosh vector-racing board game by Luc De Bois (Tricky Soft) for up
  to five human or computer players on custom or bundled circuits.
developer: Luc De Bois
publisher: Tricky Soft
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 6ada956cc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Carotto 1.0.4 BinHex archive on
      Classic 68K at 800x600. Boots cleanly to the Carotto title screen, opens the
      bundled Circuits folder via Circuit -> Open Circuit to load Bertrand's Big B,
      enables three racers (Red, Blue, Green), starts the race via Game -> Start, and places
      all three cars on the starting grid with Red advancing to Mv 1 across 458
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7804
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: df1923a4d920199ed69d34a50d6f924824dd7dadd901d2222a2498e852ffff95
    size_bytes: 666389
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/carotto-104.hqx
    - https://github.com/benletchford/systemless/issues/7804
    license: Freeware
    rights_holder: Luc De Bois / Tricky Soft
    permission: >-
      Author-submitted Info-Mac distribution by Luc De Bois (debois@pmps14.cern.ch,
      September 21, 1993).
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Carotto 1.0.4 and the
      bundled Circuits folder (666,389 bytes, SHA-256
      df1923a4d920199ed69d34a50d6f924824dd7dadd901d2222a2498e852ffff95).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ebf1cdc1b51f5e0cd4d16abb8d6308ba1778d2c5c129cb1601e2fee540717de0
    size_bytes: 7651
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7804
    rights_holder: Luc De Bois / Tricky Soft
    permission: >-
      Fresh Systemless capture from the freely redistributable Carotto 1.0.4
      Macintosh Info-Mac distribution.
    notes: >-
      510-by-344 content-only Classic 68K gameplay capture showing a three-car race
      starting on the Bertrand's Big B circuit with Red, Blue, and Green racers enabled
      and no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/carotto-104.hqx
- https://github.com/benletchford/systemless/issues/7804
---

Carotto 1.0.4 is a classic Macintosh turn-based vector-racing board game by Luc
De Bois (Tricky Soft). Draw your own track with the mouse or load one of the
bundled circuits (such as Monaco, Italy, Brazil, or Bertrand's Big B), pick up
to five human or Mac-controlled racers, and manage your speed vector around
corners to set the fastest lap.

![Carotto 1.0.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/eb/ebf1cdc1b51f5e0cd4d16abb8d6308ba1778d2c5c129cb1601e2fee540717de0.png)
