---
id: poing
kind: game
title: Poing! 1.1
summary: >-
  Fast, colorful Classic Macintosh arcade game by Rick Holzgrafe (Semicolon
  Software) where you place angled bumpers on the fly to bounce a speeding ball into
  ringing bell targets before time runs out.
developer: Rick Holzgrafe
publisher: Semicolon Software
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 49e0c3027
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Poing! 1.1 BinHex archive on
      Classic 68K at 640x480 8-bit 256-color depth. Boots cleanly to the attract screen,
      starts Level 1 (Bells, Balls, and Bumpers) via New Game and Begin, counts down
      into active gameplay with the moving silver ball and golden bell target, and places
      angled bumpers via Z/X that deflect the ball cleanly across 470 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7783
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 20dcaa3079d2fa4e237ee79f52d50adee57f67568aa8667c45e832e83eefce63
    size_bytes: 569951
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/poing-11.hqx
    - https://github.com/benletchford/systemless/issues/7783
    license: Shareware
    rights_holder: Rick Holzgrafe (Semicolon Software)
    permission: >-
      Author-submitted Info-Mac shareware distribution by Rick Holzgrafe
      (rick@kagi.com, Semicolon Software).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K Poing! 1.1
      application (569,951 bytes, SHA-256
      20dcaa3079d2fa4e237ee79f52d50adee57f67568aa8667c45e832e83eefce63).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 71d201cca230359f82029384cd50bf4238ba6f096f55a3877bc62975db2fc85a
    size_bytes: 5113
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7783
    rights_holder: Rick Holzgrafe (Semicolon Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Poing! 1.1 Macintosh
      shareware distribution.
    notes: >-
      502-by-320 content-only Classic 68K gameplay capture showing Level 1 with the
      moving silver ball, placed angled bumpers, golden bell target, live HUD, and no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/poing-11.hqx
- https://github.com/benletchford/systemless/issues/7783
---

Poing! 1.1 is a fast, colorful Classic Macintosh arcade game by Rick Holzgrafe
(Semicolon Software), author of Solitaire Till Dawn and The Tilery. Place angled
bumpers in the path of a speeding ball to deflect it into every bell target on
each level before the timer expires.

![Poing! 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/71/71d201cca230359f82029384cd50bf4238ba6f096f55a3877bc62975db2fc85a.png)
