---
id: cyclone-ii
kind: game
title: Cyclone II 1.0.2
summary: >-
  Classic Macintosh Star Castle-inspired space shoot-em-up by High Risk Ventures,
  Inc., featuring a fat PowerPC and 68K binary with full-color starfields,
  rotating shield rings, powerups, and four-channel digital sound.
developer: High Risk Ventures, Inc.
publisher: High Risk Ventures, Inc.
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 1546f27f7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Cyclone II 1.0.2 BinHex
      StuffIt archive on PowerPC at 800x600. Dismisses the shareware
      registration screen, starts a new game, rotates the FireHawk 6000 (Z),
      thrusts (Command), and fires (Option), destroying a segment of the outer
      red shield ring and advancing the score from 0 to 10 over 513 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7852
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 1546f27f7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cyclone II 1.0.2 BinHex
      StuffIt archive on Classic 68K at 800x600. Dismisses the shareware
      registration screen, starts a new game, rotates the FireHawk 6000 (Z),
      thrusts (Command), and fires (Option), destroying a segment of the outer
      red shield ring and advancing the score from 0 to 10 over 513 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7852
runtime:
  executable_path: Cyclone II ƒ/Cyclone II
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cyclone-ii-102.hqx
    expected_sha256: 307fa96094253260335e6b3e7859d1b33fa1a256eeaa4d9bab14b7af8609d273
    expected_size: 1696560
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cyclone-ii-102.hqx
    - https://github.com/benletchford/systemless/issues/7852
    license: Shareware
    rights_holder: High Risk Ventures, Inc.
    permission: >-
      Author-submitted Info-Mac shareware distribution by High Risk Ventures,
      Inc. (1996) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat PowerPC and
      68K Cyclone II 1.0.2 application (1,696,560 bytes, SHA-256
      307fa96094253260335e6b3e7859d1b33fa1a256eeaa4d9bab14b7af8609d273).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cyclone-ii/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7852
    rights_holder: High Risk Ventures, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Cyclone II 1.0.2
      Macintosh Info-Mac shareware distribution.
    notes: >-
      642-by-482 content-only PowerPC gameplay capture showing the FireHawk
      6000 in flight after blasting a segment of the outer red shield ring
      (Score 10, Bonus 2920, Level 1), with no Classic Mac menu bar or window
      chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cyclone-ii-102.hqx
- https://github.com/benletchford/systemless/issues/7852
---

Cyclone II 1.0.2 is a classic Macintosh arcade shoot-em-up by High Risk
Ventures, Inc. (creators of PegLeg), inspired by the arcade game Star Castle.
Piloting the FireHawk 6000 across full-color deep-space starfields, players
blast through three rotating concentric shield rings while dodging guided mines
to destroy the central enemy base.

![Cyclone II 1.0.2 gameplay](incoming/cyclone-ii/gameplay.png)
