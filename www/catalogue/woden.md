---
id: woden
kind: game
title: Woden 1.3
summary: >-
  Classic PowerPC Macintosh vertical scrolling space shoot-'em-up by Yuuki
  Hashimoto featuring five stages, twin lasers, and fireworks smart bombs.
developer: Yuuki Hashimoto
publisher: Yuuki Hashimoto
year: 1996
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
    systemless_version: cb118e50d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged woden-ppc-13.hqx archive on
      PowerPC at 640x480. Dismisses the shareware dialog, reaches the Woden Top 8 attract
      screen, starts Stage 1 from the Game menu, and runs live vertical scrolling
      shoot-'em-up gameplay with player ship movement, twin laser fire, and descending enemy
      ships across 870 frontend ticks (888 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8393
runtime:
  executable_path: Woden-ppc-13us/Woden1.3
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: f6cc5b0173892c8879ec0c7e6080270673562bc50af59af58624cf6aa72f2747
    size_bytes: 2642706
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/woden-ppc-13.hqx
    - https://github.com/benletchford/systemless/issues/8393
    license: Shareware
    rights_holder: Yuuki Hashimoto
    permission: "Author-submitted classic Macintosh shareware game (From: Yuuki Hashimoto, hashi@abacus.csse.muroran-it.ac.jp) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive woden-ppc-13.hqx (2,642,706 bytes,
      SHA-256 f6cc5b0173892c8879ec0c7e6080270673562bc50af59af58624cf6aa72f2747) containing
      the PowerPC application Woden-ppc-13us/Woden1.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4952f30ec5cd613f3297356cad2a6cbe2eefbbb55377cd5e5823e63cdfced67e
    size_bytes: 30895
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8393
    license: Shareware
    rights_holder: Yuuki Hashimoto
    permission: >-
      Fresh Systemless capture from the freely redistributable Woden 1.3 PPC Info-Mac
      distribution.
    notes: >-
      PowerPC 640x480 content-only gameplay capture of Woden 1.3 showing live Stage 1
      combat with twin lasers, an incoming enemy fighter, HUD, and key information
      sidebar.
---

![Woden 1.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/49/4952f30ec5cd613f3297356cad2a6cbe2eefbbb55377cd5e5823e63cdfced67e.png)

**Woden 1.3** is a classic PowerPC Macintosh vertical scrolling space
shoot-'em-up by **Yuuki Hashimoto**.

Pilot the starfighter *Woden* across five stages, dodging hazards and blasting
waves of enemy ships with twin lasers (`Shift`) and fireworks smart bombs
(`Command`), steering with the numeric keypad (`8`, `4`, `6`, `2`).
