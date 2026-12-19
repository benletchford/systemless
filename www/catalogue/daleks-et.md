---
id: daleks-et
kind: game
title: Daleks ET 2.0
summary: >-
  Classic Macintosh color Daleks strategy game built with MacZoop, where you
  outmanoeuvre pursuing robots and lure them into colliding with each other.
developer: Jeremy
publisher: Jeremy
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: dc593ac5b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged daleks-et-20.hqx archive on
      PowerPC at 800x600. Boots into level 1 with full-color sprites, responds to numeric
      keypad movement (1, 2, 4) with smooth player and Dalek movement across 418
      frontend ticks (418 guest ticks) and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8375
runtime:
  executable_path: Daleks ET 2.0/Daleks ET 2.0 PPC
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 1063c69a8afddb2e20a0b186431cbb5cb1ed085bc1910483915e09c5f4c717ea
    size_bytes: 143155
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/daleks-et-20.hqx
    - https://github.com/benletchford/systemless/issues/8375
    license: Freeware
    rights_holder: Jeremy
    permission: "Author-submitted classic Macintosh freeware (\"send me something cool\"-ware) distributed via the Info-Mac Archive (From: cft1@pop.pitt.edu, June 1997)."
    notes: >-
      Original BinHex-encoded archive daleks-et-20.hqx (143,155 bytes, SHA-256
      1063c69a8afddb2e20a0b186431cbb5cb1ed085bc1910483915e09c5f4c717ea) containing Daleks ET
      2.0 PPC and Daleks ET 2.0 68k.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 94460f2f7cbbf28eee30f4be30f4ab4cf09cf4105a18003456727f6622aaf92d
    size_bytes: 9441
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8375
    license: Freeware
    rights_holder: Jeremy
    permission: >-
      Fresh Systemless capture from the freely redistributable Daleks ET 2.0 Info-Mac
      distribution.
    notes: >-
      PowerPC 600x414 content-only gameplay capture of Daleks ET 2.0 showing level 1
      after numeric keypad movement with pursuing Daleks, sonic screwdriver icon, level
      counter, and score display.
---

![Daleks ET 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/94/94460f2f7cbbf28eee30f4be30f4ab4cf09cf4105a18003456727f6622aaf92d.png)

**Daleks ET 2.0** (1997) is a classic Macintosh color implementation of **Daleks**
by **Jeremy**, rebuilt on the MacZoop application framework with animated sprites
and a standard Mac OS interface.

Surrounded by relentless robots that always march straight toward you, use the
numeric keypad to dodge their pursuit and lure them into crashing into each other
and into piles of rubble. When cornered, rely on your sonic screwdriver or
teleport to survive another round.
