---
id: mille-bornes
kind: game
title: Mille Bornes 1.2.1
summary: >-
  Classic Macintosh 68K adaptation of the French auto-racing card game by Greg
  Abbas, featuring an 8-bit color marble game board, animated race progress
  indicators, and head-to-head play against the computer.
developer: Greg Abbas
publisher: Greg Abbas
year: 1992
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
    systemless_version: 829aa2ff7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Mille Bornes 1.2.1 BinHex
      archive (mb.sea/Mille Bornes) on Classic 68K at 800x600. Boots to the animated Mille
      Bornes splash screen, opens the 640x480 marble game board on click, deals opening
      hands via Click To Deal, plays a Green Light (Roll) card and a 75-mile distance
      card (advancing the player car and updating score from 0 to 75 while the computer
      plays two 100-mile cards to 200 and the deck drops from 87 to 83) across 1,340
      frontend ticks (1,940 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7746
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
    sha256: 0717dc197aec992357e9413cdd4f99c2794a453ff8fd8ad3f4eb5244e1b28e1f
    size_bytes: 298256
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mille-bornes-121.hqx
    - https://github.com/benletchford/systemless/issues/7746
    license: Freeware
    rights_holder: Greg Abbas
    permission: >-
      Author-submitted Info-Mac freeware distribution (submitted by Greg Abbas,
      dormouse@media-lab.mit.edu, 13 June 1992).
    notes: >-
      Original BinHex-encoded self-extracting archive containing the Classic 68K
      Mille Bornes 1.2.1 application (298,256 bytes, SHA-256
      0717dc197aec992357e9413cdd4f99c2794a453ff8fd8ad3f4eb5244e1b28e1f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 47cc6186548d21920904b31d22e12b8bd7ca38e9ff94f2ec2460f357fa9c7ed5
    size_bytes: 38344
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7746
    rights_holder: Greg Abbas
    permission: >-
      Fresh Systemless capture from the freely redistributable Mille Bornes 1.2.1
      Macintosh freeware distribution.
    notes: >-
      638-by-460 content-only Classic 68K gameplay capture showing the marble card
      table with both players' mileage counters and cars (200 vs 75), active Green Light
      battle piles, played distance cards, player hand, and remaining deck count,
      excluding the Classic Mac menu bar and window frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mille-bornes-121.hqx
- https://github.com/benletchford/systemless/issues/7746
---

![Mille Bornes 1.2.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/47/47cc6186548d21920904b31d22e12b8bd7ca38e9ff94f2ec2460f357fa9c7ed5.png)

Mille Bornes 1.2.1 is a classic 68K Macintosh adaptation of the traditional
French auto-racing card game, written by Greg Abbas in 1992 as an 8-bit color
rewrite inspired by Robert Harris's *1000 Miles*. Race against the computer to
reach 1,000 miles by playing Roll, Distance, Hazard, Remedy, and Safety cards
on a marbled card table with animated progress cars.
