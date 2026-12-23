---
id: digital-vendetta
kind: game
title: Digital Vendetta
summary: >-
  1999 classic Macintosh two-player artillery arcade game by Mattias Sundström
  (Josefin Software) where two cannons battle across procedural mountain
  terrain with a weapon shop.
developer: Mattias Sundström (Josefin Software)
publisher: Josefin Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 054821a49
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged dig-ven.hqx archive on
      68K. Verifies full-screen 800x600 title screen, readying both players
      (Space / Keypad 0), weapon shop, Round 1 mountain battlefield, adjusting
      cannon power (w key: 0 -> 27), firing a simultaneous Baby Missile volley,
      projectile flight, and shield damage (100 -> 90), with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8864
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/dig-ven.hqx
    expected_sha256: 9955caeea66dbca45e0e41a2f3fb5bcec44e2c0936844504dd3e3fcd2c879d95
    expected_size: 776586
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/dig-ven.hqx
    - https://github.com/benletchford/systemless/issues/8864
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Mattias Sundström (Josefin Software)
    permission: >-
      Submitted directly by the author (i3suma@itek.chalmers.se) to the
      Info-Mac archive for public distribution on 1999-08-19.
    notes: >-
      Original BinHex archive dig-ven.hqx (776,586 bytes, SHA-256
      9955caeea66dbca45e0e41a2f3fb5bcec44e2c0936844504dd3e3fcd2c879d95).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/digital-vendetta/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8864
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Mattias Sundström (Josefin Software)
    permission: >-
      Captured from the unchanged dig-ven.hqx archive running in Systemless.
---

![Digital Vendetta gameplay](incoming/digital-vendetta/screenshot.png)

**Digital Vendetta** is a 1999 classic Macintosh two-player artillery arcade
game by Mattias Sundström (Josefin Software). Buy missiles, rollers, and nukes
in the between-round weapon shop, then aim your cannon across procedural
mountain terrain and fire simultaneous volleys to knock out your opponent's
shields.
