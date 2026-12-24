---
id: galactica-112
kind: game
title: Galactica 1.1.2
summary: >-
  1997 classic Macintosh 4X space strategy game by Edmund Zavada and James
  Whitehouse focused on galactic exploration, planetary colonization, ship
  construction, and turn-based conquest.
developer: Edmund Zavada & James Whitehouse
publisher: Edmund Zavada
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 6d9a536dd
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged galactica-112.hqx archive
      on Classic 68K. Boots cleanly to the Shareware Registration dialog,
      dismisses it via Not Yet, dismisses the Welcome and credits windows,
      creates and saves a new single-player galaxy, logs in as player A,
      renders the Sector View and Procyon star system panel, and advances from
      Turn 1 to Turn 2 completing construction of starship Traveler at Procyon
      across 1,270 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8891
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/galactica-112.hqx
    expected_sha256: de5260fced2d9d8ff500ec712b7e88cb37385d6f6487aba7641d59054a37ede3
    expected_size: 1618509
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/galactica-112.hqx
    - https://github.com/benletchford/systemless/issues/8891
    license: Shareware (freely redistributable unmodified)
    rights_holder: Edmund Zavada
    permission: >-
      Submitted by Edmund Zavada (ezavada@io.com) to the Info-Mac archive. The
      in-app registration dialog expressly states: "Galactica is shareware.
      This means that you may freely distribute the unmodified package, but if
      you decide to keep it, please pay $10 for it."
    notes: >-
      Original BinHex archive galactica-112.hqx (1,618,509 bytes, SHA-256
      de5260fced2d9d8ff500ec712b7e88cb37385d6f6487aba7641d59054a37ede3),
      containing the Galactica 1.1.2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/galactica-112/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8891
    license: Shareware (freely redistributable unmodified)
    rights_holder: Edmund Zavada
    permission: >-
      Captured from the unchanged galactica-112.hqx archive running in
      Systemless.
---

![Galactica 1.1.2 gameplay](incoming/galactica-112/screenshot.png)

**Galactica 1.1.2** is a 1997 classic Macintosh turn-based 4X space strategy
game by Edmund Zavada and James Whitehouse featuring star system management,
technology research, starship construction, and galactic exploration.
