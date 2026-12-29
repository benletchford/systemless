---
id: line-up
kind: game
title: Line Up! 2.0.2
summary: >-
  Classic Macintosh Connect Four board game by Berrie Kremers for one or two
  players with animated disc drops, color graphics, and selectable AI search depth.
developer: Berrie Kremers
publisher: Berrie Kremers
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 2b507fb87
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Line Up! 2.0.2 BinHex archive
      on Classic 68K. Dismisses the welcome dialog via Ok, opens File -> New to start a
      Human vs Computer match, drops red discs into columns D, C, E, and D, and
      receives animated yellow computer AI responses across 705 frontend ticks (1,272 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8006
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4c7c0a1b451b5f72136e01a893d3eec92f1e6dba0407b599e246463fd8211d80
    size_bytes: 99486
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/line-up-202.hqx
    - https://github.com/benletchford/systemless/issues/8006
    license: Freeware
    rights_holder: Berrie Kremers
    permission: >-
      Freely redistributable Info-Mac archive submitted directly by author Berrie
      Kremers (Berrie.Kremers@kub.nl).
    notes: >-
      Original BinHex-encoded Macintosh archive for Line Up! 2.0.2 (99,486 bytes,
      SHA-256 4c7c0a1b451b5f72136e01a893d3eec92f1e6dba0407b599e246463fd8211d80).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f63ac88939a5add736eb4852f70126d0d2dcf4e0302e1a84d8caaad84e3ea0e2
    size_bytes: 2441
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8006
    rights_holder: Berrie Kremers
    permission: >-
      Fresh Systemless capture from the freely redistributable Line Up! 2.0.2
      distribution.
    notes: >-
      350-by-260 content-only Classic 68K gameplay capture showing the blue 7x6
      Connect Four grid (columns A-G) with red player discs, yellow computer discs, and an
      animated yellow disc dropping in column C.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/line-up-202.hqx
- https://github.com/benletchford/systemless/issues/8006
---

Line Up! 2.0.2 is a 1994 classic Macintosh Connect Four board game by Berrie
Kremers supporting one-player matches against a computer opponent with
configurable search depth as well as two-player games.

Click **Ok** on the welcome dialog, choose **File → New** to pick Human or
Computer players, and click any column (**A–G**) to drop your disc.
