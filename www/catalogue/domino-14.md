---
id: domino-14
kind: game
title: Domino 1.4
summary: >-
  Classic 68K Macintosh four-player partnership dominoes (Dominó a compañeros)
  with computer partners and opponents on a green felt table.
developer: Akio Iino
publisher: Akio Iino
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 5a4525ee4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged domino-14.hqx archive on
      Classic 68K at 800x600. Boots cleanly to the Preferences dialog, starts a four-player
      partnership game on OK, plays a domino from the player's hand onto the table,
      advances through all three computer players' turns, and returns control to the player
      across 483 frontend ticks (1,060 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8411
runtime:
  executable_path: Domino v1.4/Domino
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 18b2aa3289829284f90c42dd0e37d6ef3e27358e02317b73b12d68c0adc75294
    size_bytes: 220280
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/domino-14.hqx
    - https://github.com/benletchford/systemless/issues/8411
    license: Freeware
    rights_holder: Akio Iino
    permission: >-
      Classic Macintosh freeware partnership dominoes game (Dominó a compañeros Ver
      1.4, © by Akio Iino "Pepeíno", 1996-1997) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded StuffIt archive domino-14.hqx (220,280 bytes, SHA-256
      18b2aa3289829284f90c42dd0e37d6ef3e27358e02317b73b12d68c0adc75294) containing
      Domino v1.4/Domino.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1859a27be21432193e59860ccdf4e4e92a5ebe7f6038472259321115b27c0e75
    size_bytes: 3981
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8411
    license: Freeware
    rights_holder: Akio Iino
    permission: >-
      Fresh Systemless capture from the freely redistributable Domino 1.4 Info-Mac
      distribution.
    notes: >-
      Classic 68K 624x428 content-only gameplay capture of Domino 1.4 showing the
      four-player table, active domino chain, and player hand.
---

![Domino 1.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/18/1859a27be21432193e59860ccdf4e4e92a5ebe7f6038472259321115b27c0e75.png)

**Domino 1.4** (*Dominó a compañeros*) is a classic 68K Macintosh four-player
partnership dominoes game by **Akio Iino** ("Pepeíno"), released in 1997.

Choose your computer partner and target score in the preferences dialog, then
play classic block dominoes against a pair of computer opponents on a green felt
table.
