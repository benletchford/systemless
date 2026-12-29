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
aliases:
- /bezique-10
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
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 65560dc1a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bezique 1.0 BinHex archive
      (bezique.hqx) on Classic 68K. Boots cleanly to the initial cut screen, clicks I deal
      first to deal eight-card hands with the K♠ trump card and scorepad, selects 10♠
      and clicks Lead card, receives the computer's 10♥ reply, and transitions to the No
      meld / Meld phase across 270 frontend ticks (870 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7672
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
    - https://github.com/benletchford/systemless/issues/7672
    license: Freeware
    rights_holder: Bill Hale
    permission: Author-submitted freeware uploaded by Bill Hale to the Info-Mac Archive on 29
      July 1992 for public redistribution.
    notes: Original BinHex-encoded StuffIt 1.5.1 archive bezique.hqx (118,445 bytes, SHA-256 a41437ba091a35bc0b2b163a7078075575b3e9ee78b4f8eff05ebcadbe0ce468)
      containing Bezique 1.0 for Classic 68K Macintosh.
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
- id: capture-bezique-10
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: eecd7cc171669754dbaa3b70ec0bd950f48381980caed148e51ccc68570411e4
    size_bytes: 4268
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7672
    rights_holder: Bill Hale
    permission: Fresh Systemless capture from the freely redistributable freeware Bezique 1.0
      Macintosh distribution.
    notes: 630-by-378 content-only Classic 68K gameplay capture showing Bezique 1.0 after leading
      10♠ against the computer's 10♥ with K♠ trump, remaining hands, scorepad, and No meld / Meld
      controls, excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/bezique.hqx
- https://github.com/benletchford/systemless/issues/7672
---

**Bezique 1.0** is a 1992 Classic 68K Macintosh implementation of the classic
two-player French trick-taking and melding card game, written by Bill Hale.

![Bezique 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/84/840f3b67bcb65b2b2e634d1b6fef91b1fe48a5b6464adbfc3d9e978232794fad.png)

Cut for first deal, lead and win tricks against the computer opponent, and
declare melds such as marriages, sequences, and bezique to build your score
on the running notepad.
