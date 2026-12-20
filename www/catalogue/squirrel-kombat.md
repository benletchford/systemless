---
id: squirrel-kombat
kind: game
title: Squirrel Kombat 1.0
summary: >-
  Classic PowerPC Macintosh shareware 2D fighting game by Monkey Farm Software
  featuring fast-paced squirrel combat, combos, special moves, and interactive
  arenas.
developer: Monkey Farm Software
publisher: Monkey Farm Software
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 77d3041bd
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged squirrel-kombat-10.hqx
      archive on PowerPC (Squirrel Kombat/Squirrel Kombat). Verifies the Monkey
      Farm Software splash screen, loading bar, shareware Register dialog
      countdown, pressing Return to enter Round 1 combat, and live fighting with
      keyboard movement, jumping, health bar updates, and timer progression
      (0:59 to 0:57) across 1,115 frontend ticks (1,115 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8488
runtime:
  executable_path: Squirrel Kombat/Squirrel Kombat
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/squirrel-kombat-10.hqx
    expected_sha256: 5779a05090cf3bb4213d2fe2b8f38cf3f52fdbefffd5dab2e08d04f1e458dde4
    expected_size: 3353454
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/squirrel-kombat-10.hqx
    - https://github.com/benletchford/systemless/issues/8488
    license: Shareware
    rights_holder: Monkey Farm Software
    permission: >-
      Explicitly labeled shareware ($15 registration) in the in-game Register
      dialog and submitted directly by Monkey Farm Software
      (monkeyfarm@monkeyfarm.com) to the public Info-Mac archive.
    notes: >-
      Original BinHex archive squirrel-kombat-10.hqx (3,353,454 bytes, SHA-256
      5779a05090cf3bb4213d2fe2b8f38cf3f52fdbefffd5dab2e08d04f1e458dde4)
      containing the PowerPC Squirrel Kombat 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/squirrel-kombat/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8488
    license: Shareware
    rights_holder: Monkey Farm Software
    permission: >-
      Captured from the unchanged squirrel-kombat-10.hqx archive running in
      Systemless.
---

![Squirrel Kombat 1.0 gameplay](incoming/squirrel-kombat/gameplay.png)

**Squirrel Kombat 1.0** is a classic PowerPC Macintosh shareware 2D fighting
game created by Monkey Farm Software in 1999. Battle AI opponents or a second
player across interactive arenas with normal attacks, combos, special moves,
and multiple modes including one-on-one, practice, tournament, and two-on-two.
