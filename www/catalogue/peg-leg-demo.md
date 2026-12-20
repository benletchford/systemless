---
id: peg-leg-demo
kind: game
title: PegLeg Demo
summary: >-
  Classic Macintosh 68K and PowerPC arcade shoot-'em-up by Sean Ansorge and
  Changeling Software, piloting the Mach Z Battalion Blaster against waves of alien
  pirates across full-screen 256-color sectors.
developer: Sean Ansorge
publisher: Changeling Software
year: 1994
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: aebb75454
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged peg-leg-demo.hqx archive on
      PowerPC (PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo). Verifies 8-bit depth prompt
      (Sure), title screen rendering, clicking New Game, warping into Sector 1, mouse
      steering of the Mach Z Battalion Blaster, and firing plasma shots at descending
      alien pirates across 630 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8456
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: aebb75454
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged peg-leg-demo.hqx archive on 68K
      (PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo). Verifies title screen rendering,
      clicking New Game, warping into Sector 1, and live Sector 1 gameplay with mouse
      steering and descending enemy wave across 595 frontend ticks (1,195 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8456
runtime:
  executable_path: PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: cb28538eda39c40f8a8d780212a24de638731a158d521b01724f9a2842cc8b9d
    size_bytes: 1220601
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/com/peg-leg-demo.hqx
    - https://github.com/benletchford/systemless/issues/8456
    license: Freeware Demo
    rights_holder: Sean Ansorge / Changeling Software
    permission: >-
      Original playable demo submitted directly by the author (ansorge@netcom.com,
      Sean Ansorge) to the public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded self-extracting archive peg-leg-demo.hqx (1,220,601
      bytes, SHA-256 cb28538eda39c40f8a8d780212a24de638731a158d521b01724f9a2842cc8b9d)
      containing the Fat binary executable PegLeg Demo.sea/PegLeg Demo ƒ/PegLeg™ Demo.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 87113a64c95603a83766528be4b3f15a90efc56d64204f65e44119c5de9446ec
    size_bytes: 16140
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8456
    license: Freeware Demo
    rights_holder: Sean Ansorge / Changeling Software
    permission: Captured from the unchanged peg-leg-demo.hqx archive running in Systemless.
---

![PegLeg Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/87/87113a64c95603a83766528be4b3f15a90efc56d64204f65e44119c5de9446ec.png)

**PegLeg Demo** is a classic 1994 Macintosh arcade shoot-'em-up by Sean Ansorge
and Changeling Software, distributed as a Fat binary for both 68K and PowerPC
Macs. Pilot the Mach Z Battalion Blaster across full-screen 256-color space
sectors, dodging and blasting waves of alien pirates.
