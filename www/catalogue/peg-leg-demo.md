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
aliases:
- /pegleg-demo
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
  - date: "2026-10-01"
    tester: Catalogue maintainer
    systemless_version: 4a8505e2 + local catalogue preview
    architecture: 68k
    environment: >-
      Release-mode Chrome preview of the unchanged StuffIt demo. Clicked New Game and
      reached the live arcade playfield. Moving the browser mouse moved the ship from
      the middle to the upper-left and back. One exact archive fetch. Two 10-second
      gameplay samples measured 55.6 and 55.9 host FPS, 59.0 and 59.8 guest ticks per
      second, maximum measured frames of 25.9 and 25.3 ms, and minimum audio queues of 121
      and 120 ms.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3598
  - date: "2026-10-01"
    tester: Catalogue maintainer
    systemless_version: 0.70.1 + deterministic play runner
    architecture: 68k
    environment: >-
      Replayed the unchanged StuffIt demo, clicked New Game, reached the live
      playfield, and observed mouse movement change the ship and playfield state.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3598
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
- id: alternate-package
  role: supplement
  format: sit
  source:
    type: sha256
    sha256: 93c88cc8f63d52955258e7e9f4e1d8a802c46f02159680bbbda3d6455d2f29c8
    size_bytes: 602217
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://classicmacdemos.com/pegleg
    - https://info-mac.org/viewtopic.php?t=5105
    rights_holder: Changeling Software / Sean Ansorge
    permission: The limited PegLeg demo was publicly distributed through the Info-Mac archive
      in 1997. This is the demo application, not the retail game. No bundled Read Me or additional
      redistribution restriction is present in this StuffIt archive.
    notes: Unchanged 602,217-byte StuffIt archive, SHA-256 93c88cc8f63d52955258e7e9f4e1d8a802c46f02159680bbbda3d6455d2f29c8.
- id: capture-pegleg-demo
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 88d8bb51048389470081b228e80908784defdd7e1156142f9e1e0da8e995c92d
    size_bytes: 11887
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3598
    permission: Fresh gameplay capture made from the original demonstration archive for this catalogue
      entry. The underlying game artwork remains its owners' property.
    notes: 643-by-484 direct Chrome capture of the live arcade playfield. The crop excludes website
      framing, Mac desktop, menu bar, and window frame. PNG SHA-256 88d8bb51048389470081b228e80908784defdd7e1156142f9e1e0da8e995c92d,
      11,887 bytes.
references:
- https://classicmacdemos.com/pegleg
- https://info-mac.org/viewtopic.php?t=5105
---

![PegLeg Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/87/87113a64c95603a83766528be4b3f15a90efc56d64204f65e44119c5de9446ec.png)

**PegLeg Demo** is a classic 1994 Macintosh arcade shoot-'em-up by Sean Ansorge
and Changeling Software, distributed as a Fat binary for both 68K and PowerPC
Macs. Pilot the Mach Z Battalion Blaster across full-screen 256-color space
sectors, dodging and blasting waves of alien pirates.
