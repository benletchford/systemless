---
id: bezique
kind: game
title: Bezique 1.0
summary: >-
  Classic 1992 Macintosh 68K two-player trick-taking and melding card game
  against the computer, featuring crisp 1-bit card art, a running scorepad, and built-in
  rules documentation.
developer: Bill Hale
publisher: Info-Mac Archive
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 2476398be
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bezique.hqx archive on Classic
      68K (--prefer-classic-68k) at 800x600. Boots to the opening cut screen, deals an
      8-card hand with King of Spades trump, selects the 10 of Spades, leads it into
      the first trick against the computer's 10 of Hearts, and reaches the No meld / Meld
      prompt across 435 frontend ticks (1,035 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8200
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: a41437ba091a35bc0b2b163a7078075575b3e9ee78b4f8eff05ebcadbe0ce468
    size_bytes: 118445
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/bezique.hqx
    - https://github.com/benletchford/systemless/issues/8200
    license: Freeware
    rights_holder: Bill Hale
    permission: >-
      Author-submitted freeware uploaded by Bill Hale to the Info-Mac Archive on 29
      July 1992 for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt 1.5.1 archive bezique.hqx (118,445 bytes,
      SHA-256 a41437ba091a35bc0b2b163a7078075575b3e9ee78b4f8eff05ebcadbe0ce468) containing
      Bezique 1.0 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 840f3b67bcb65b2b2e634d1b6fef91b1fe48a5b6464adbfc3d9e978232794fad
    size_bytes: 4268
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8200
    rights_holder: Bill Hale
    permission: >-
      Fresh Systemless capture from the freely redistributable Bezique 1.0 Info-Mac
      archive distribution.
    notes: >-
      632-by-378 content-only Classic 68K gameplay capture showing Bezique 1.0
      mid-hand after leading the 10 of Spades against the computer's 10 of Hearts, with the
      No meld / Meld controls and scorepad visible.
---

**Bezique 1.0** is a 1992 Classic 68K Macintosh implementation of the classic
two-player French trick-taking and melding card game, written by Bill Hale.

![Bezique 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/84/840f3b67bcb65b2b2e634d1b6fef91b1fe48a5b6464adbfc3d9e978232794fad.png)

Cut for first deal, lead and win tricks against the computer opponent, and
declare melds such as marriages, sequences, and bezique to build your score
on the running notepad.
