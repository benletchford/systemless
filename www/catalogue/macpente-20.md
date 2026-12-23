---
id: macpente-20
kind: game
title: MacPente 2.0
summary: >-
  1992 classic Macintosh shareware adaptation of the board game Pente by Fred
  Moulden, Jr., where players compete on a 19x19 grid to line up five stones in
  a row or capture five opponent pairs.
developer: Fred Moulden, Jr.
publisher: Fred Moulden, Jr.
year: 1992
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
    systemless_version: 8eb54626f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged pente.hqx archive on 68K.
      Verifies the shareware dialog, entering Test Drive and Continue, opening
      the 19x19 Pente board, and playing multi-turn moves obeying tournament
      opening rules (001: 0, 0 / 1,-1; 002: -3,-4 / 2,-2; 003: -1,-3) with move
      log updates and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8868
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
    expected_sha256: 5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184
    expected_size: 36162
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/pente.hqx
    - https://github.com/benletchford/systemless/issues/8868
    license: Shareware (Info-Mac archive distribution)
    rights_holder: Fred Moulden, Jr.
    permission: >-
      Unmodified shareware package with an in-app Test Drive notice, distributed
      publicly via the Info-Mac archive on 1992-12-02.
    notes: >-
      Original BinHex/Compact Pro archive pente.hqx (36,162 bytes, SHA-256
      5eb14e39c23b031843b9e41dbf50b2524cd60b7dd5488cd7f02ff4a7f91b8184).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/macpente-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8868
    license: Shareware (Info-Mac archive distribution)
    rights_holder: Fred Moulden, Jr.
    permission: >-
      Captured from the unchanged pente.hqx archive running in Systemless.
---

![MacPente 2.0 gameplay](incoming/macpente-20/screenshot.png)

**MacPente 2.0** is a 1992 classic Macintosh shareware version of the board game
Pente by Fred Moulden, Jr. Place white and black stones on the 19x19 grid to
form an unbroken line of five stones or capture five opponent pairs, with three
play modes, three difficulty levels, and a live move log.
