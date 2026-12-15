---
id: kazs-checkers-10
kind: game
title: Kaz's Checkers 1.0
summary: >-
  Classic Macintosh 68K checkers game by Andrew Kisliakov supporting human versus
  computer or two-player matches, saved games, move history replay, and a
  ten-player Hall of Fame.
developer: Andrew Kisliakov
publisher: Andrew Kisliakov
year: 1996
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
    systemless_version: 00fc9e74a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Kaz's Checkers 1.0 BinHex
      archive (kazcheckers Folder/Kaz's Checkers) on Classic 68K at 800x600. Boots cleanly,
      dismisses the unregistered shareware prompt via Continue, opens New Game from the
      Main Menu, starts a match on the 8x8 board, and plays alternating Black and Red
      moves advancing to Turn 3 across 435 frontend ticks (1,035 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7758
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 15bbb8d2074eb04c8d3ce78da5a006f3977104862b12f30c5fdb2188fb910d5d
    size_bytes: 93056
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/kazs-checkers-10.hqx
    - https://github.com/benletchford/systemless/issues/7758
    license: Shareware
    rights_holder: Andrew Kisliakov
    permission: >-
      Author-submitted Info-Mac shareware distribution by Andrew Kisliakov
      (gatrav@magna.com.au), published directly to the public Info-Mac archive.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K Kaz's
      Checkers 1.0 application (93,056 bytes, SHA-256
      15bbb8d2074eb04c8d3ce78da5a006f3977104862b12f30c5fdb2188fb910d5d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8917c20db5eb6a788cad0f03a4d1579f88f0389d224c1daea688882af1772fcb
    size_bytes: 5502
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7758
    rights_holder: Andrew Kisliakov
    permission: >-
      Fresh Systemless capture from the freely redistributable Kaz's Checkers 1.0
      Macintosh shareware distribution.
    notes: >-
      639-by-459 content-only Classic 68K gameplay capture showing an in-progress
      Turn 3 match on the 8x8 checkers board with Black and Red pieces and sidebar status
      panels, excluding the Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/kazs-checkers-10.hqx
- https://github.com/benletchford/systemless/issues/7758
---

![Kaz's Checkers 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/89/8917c20db5eb6a788cad0f03a4d1579f88f0389d224c1daea688882af1772fcb.png)

Kaz's Checkers 1.0 is a Classic Macintosh 68K checkers game by Andrew Kisliakov.
Play against a configurable computer opponent or head-to-head with a friend,
save and load matches, step through game histories, and compete for a spot in
the ten-player Hall of Fame.
