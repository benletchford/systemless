---
id: holdem-master-11
kind: game
title: HoldemMaster 1.1 Demo
summary: >-
  Classic Macintosh 68K Texas Hold'em poker simulator and odds analyzer by Steven
  Loh featuring up to nine computer opponents, live pot odds, and customizable
  player strategies.
developer: Steven Loh
publisher: Info-Mac Archive
year: 1997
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
    systemless_version: e3edb7c56
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged HoldemMaster 1.1 Demo BinHex
      archive on Classic 68K (--prefer-classic-68k). Launches directly into the 10-player
      Texas Hold'em table, clicks Deal to deal pocket cards (3 of Hearts, King of
      Spades) and blinds, clicks Check/Call to call $3 into an $18 pot, and deals the flop
      (Queen of Spades, Queen of Hearts, 5 of Diamonds) with live pot odds calculation
      across 550 frontend ticks (1,145 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8039
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: d4bae6210ed7e309ff42b79ed5effcea3d6cab75b20325ae7d8f6a88ecdcd523
    size_bytes: 971393
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/holdem-master-11.hqx
    - https://github.com/benletchford/systemless/issues/8039
    license: Shareware
    rights_holder: Steven Loh
    permission: >-
      Freely redistributable Info-Mac shareware demo distribution posted by author
      Steven Loh.
    notes: >-
      Original BinHex-encoded archive containing the Macintosh application
      HoldemMaster Demo 1.1 (971,393 bytes, SHA-256
      d4bae6210ed7e309ff42b79ed5effcea3d6cab75b20325ae7d8f6a88ecdcd523).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7e9be36f2df65103a3cc074c9adf223acebcc4818002d88754ac04c53d8fae34
    size_bytes: 20200
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8039
    rights_holder: Steven Loh
    permission: >-
      Fresh Systemless capture from the freely redistributable HoldemMaster 1.1 Demo
      distribution.
---

**HoldemMaster 1.1 Demo** is a 1997 classic Macintosh Texas Hold'em poker simulator
and analyzer by Steven Loh.

Play against up to nine computer opponents with distinct playing profiles, track
real-time pot odds and possible hands for every board, and customize betting limits,
blinds, and table appearance.

![HoldemMaster 1.1 Demo gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/7e/7e9be36f2df65103a3cc074c9adf223acebcc4818002d88754ac04c53d8fae34.png)
