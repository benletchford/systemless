---
id: bezique-10
kind: game
title: Bezique 1.0
summary: >-
  Classic Macintosh two-player Bezique card game against the computer by Bill
  Hale featuring trick-taking, trump cards, melding, and an integrated scorepad.
developer: Bill Hale
publisher: Bill Hale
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
  - 800
  - 600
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
    - https://github.com/benletchford/systemless/issues/7672
    license: Freeware
    rights_holder: Bill Hale
    permission: >-
      Freeware release submitted directly by the author (Bill Hale,
      PC0TMYS@MUSIC.TCS.TULANE.EDU, 29 Jul 1992) to the public Info-Mac archive
      (/info-mac/game/crd/bezique.hqx) for public distribution.
    notes: >-
      Original BinHex-encoded StuffIt 1.5.1 archive containing Bezique 1.0 (118,445
      bytes, SHA-256 a41437ba091a35bc0b2b163a7078075575b3e9ee78b4f8eff05ebcadbe0ce468).
- id: gameplay-screenshot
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
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Bezique 1.0
      Macintosh distribution.
    notes: >-
      630-by-378 content-only Classic 68K gameplay capture showing Bezique 1.0 after
      leading 10♠ against the computer's 10♥ with K♠ trump, remaining hands, scorepad,
      and No meld / Meld controls, excluding the Classic Mac menu bar, window title
      bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/bezique.hqx
- https://github.com/benletchford/systemless/issues/7672
---

![Bezique 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/ee/eecd7cc171669754dbaa3b70ec0bd950f48381980caed148e51ccc68570411e4.png)

Bezique 1.0 is a classic Macintosh freeware implementation of the traditional
two-player French card game by Bill Hale. Play tricks against the computer, declare
marriages and bezique melds, and track scores on the integrated spiral scorepad.
