---
id: allgood-spite-and-malice
kind: game
title: Allgood Spite and Malice 3.0
summary: >-
  Classic Macintosh PowerPC shareware Spite and Malice (Cat and Mouse) card game
  by Mike Perry (Allgood Software) pitting you against a computer opponent with
  three difficulty levels and six configurable rule variations.
developer: Mike Perry
publisher: Allgood Software
year: 2003
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: e58db9cb7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Allgood Spite and Malice v3.0
      BinHex archive (Allgood  Spite & Malice v3.0/Allgood Spite & Malice) on PowerPC.
      Dismisses the shareware registration dialog via Play, starts a new game, dismisses
      the opening turn alert, drags the Ace of Hearts onto the first center build
      pile, discards the 8 of Clubs to end the turn, and completes the computer opponent's
      turn with the player's hand refilling to five cards across 810 frontend ticks
      (810 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7696
runtime:
  executable_path: Allgood  Spite & Malice v3.0/Allgood Spite & Malice
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 56bf8444fc9f0c54833dfce4706e803a271e0ee67b01c7f183913f7a09a42e63
    size_bytes: 1507202
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/allgood-spite-and-malice-30.hqx
    - https://github.com/benletchford/systemless/issues/7696
    license: Shareware
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Shareware evaluation copy ($15 registration) submitted directly to the public
      Info-Mac archive by author Mike Perry (Allgood Software).
    notes: >-
      Original BinHex-encoded archive containing the PowerPC Allgood Spite & Malice
      v3.0 application (1,507,202 bytes, SHA-256
      56bf8444fc9f0c54833dfce4706e803a271e0ee67b01c7f183913f7a09a42e63).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d78d8c6700c0b6e3c9bb70e9b5060bb07ead7ac76f672df0a2f7ae0330e023f9
    size_bytes: 98150
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7696
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Allgood
      Spite and Malice 3.0 Macintosh distribution.
    notes: >-
      636-by-439 content-only PowerPC gameplay capture showing Allgood Spite and
      Malice 3.0 mid-game after both player and computer turns, excluding the Classic Mac
      menu bar, window title bar, and host UI.
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/allgood-spite-and-malice-30.hqx
- https://github.com/benletchford/systemless/issues/7696
---

![Allgood Spite and Malice 3.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/d7/d78d8c6700c0b6e3c9bb70e9b5060bb07ead7ac76f672df0a2f7ae0330e023f9.png)

Allgood Spite and Malice 3.0 (formerly Cat and Mouse) is a classic Macintosh
PowerPC shareware card game by Mike Perry (Allgood Software). Race to empty
your payoff pile before the computer opponent by building center piles from Ace
to Queen across three difficulty levels and six configurable house-rule
variations.
