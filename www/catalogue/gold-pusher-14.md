---
id: gold-pusher-14
kind: game
title: GoldPusher 1.4
summary: >-
  Classic Macintosh 68K puzzle-action game by Willem Vree, Daniël Vree, and
  Erich Friedman where you guide Goldpusher across 207 rooms to push a pot of
  gold onto the rainbow.
developer: Willem Vree
publisher: Willem Vree
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: ad3a539c0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GoldPusher 1.4 BinHex
      archive on Classic 68K at 800x600. Boots cleanly into Demo Mode, starts
      Room 1 (1: Look around) on click, moves Goldpusher with H/J/K/L keys,
      animates enemies and boulders, and increases Score from 0 to 9 across 376
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7816
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/gold-pusher-14.hqx
    expected_sha256: 9824a42a3de896da2bdaf34a8923212562b91500ac7ab1761086c1c68b8b68c2
    expected_size: 816230
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/gold-pusher-14.hqx
    - https://github.com/benletchford/systemless/issues/7816
    license: Freeware
    rights_holder: Willem Vree
    permission: >-
      Author-submitted Info-Mac freeware distribution by Willem Vree
      (wimv@fwi.uva.nl); optional registration only enables the Show Solution
      and Record Solution features above room 20.
    notes: >-
      Original BinHex-encoded StuffIt archive containing GoldPusher 1.4 and
      Gold Edit (816,230 bytes, SHA-256
      9824a42a3de896da2bdaf34a8923212562b91500ac7ab1761086c1c68b8b68c2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gold-pusher-14/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7816
    rights_holder: Willem Vree
    permission: >-
      Fresh Systemless capture from the freely redistributable GoldPusher 1.4
      Macintosh Info-Mac distribution.
    notes: >-
      513-by-345 content-only Classic 68K gameplay capture showing Room 1
      (Look around) with Goldpusher moving along the upper ledge, the pot of
      gold, rainbow, boulders, enemies, and Score 9, with no Classic Mac menu
      bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/gold-pusher-14.hqx
- https://github.com/benletchford/systemless/issues/7816
---

GoldPusher 1.4 is a classic Macintosh 68K puzzle-action game programmed by
Willem Vree with artwork and puzzles by Daniël Vree and Erich Friedman. Guide
Goldpusher with the `H`/`J`/`K`/`L` keys (or optional mouse control) across 207
rooms of boulders, creatures, and traps to push the pot of gold directly on top
of the rainbow.

![GoldPusher 1.4 gameplay](incoming/gold-pusher-14/screenshot.png)
