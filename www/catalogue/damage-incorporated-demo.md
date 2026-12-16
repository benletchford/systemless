---
id: damage-incorporated-demo
kind: game
title: Damage Incorporated Demo
summary: >-
  Classic Macintosh 3D tactical squad first-person shooter built on the Marathon 2
  engine by Paranoid Productions and published by MacSoft.
developer: Paranoid Productions
publisher: MacSoft
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: FPS
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 46c9abe32
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Damage Incorporated Demo BinHex
      archive on PowerPC at 800x600. Boots cleanly to the title screen, advances to
      the main menu, starts a New Game through the Operation: White Night mission
      briefing and Select Fire Team dialog (Duke and Carnage), enters live 3D
      first-person gameplay, and responds to forward movement (keypad 8) and fire
      (Space) across 755 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7897
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 46c9abe32
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Damage Incorporated Demo BinHex
      archive on Classic 68K at 800x600. Boots cleanly through the title screen, main
      menu, Operation: White Night briefing, and Select Fire Team dialog into live 3D
      gameplay with forward movement and fire across 755 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7897
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
    expected_sha256: f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3
    expected_size: 18006011
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
    - https://github.com/benletchford/systemless/issues/7897
    license: Freeware demo
    rights_holder: MacSoft / WizardWorks Group, Inc.
    permission: >-
      Explicitly granted by MacSoft in the Info-Mac submission header and bundled
      "Read This" file: "You may distribute this Demonstration Version of Damage
      Incorporated freely using whatever means (electronic, via magnetic or optical
      media, or through whatever means you desire) and to whomever you see fit, as
      long as it is left unaltered and this 'Read This' file is included with it."
    notes: >-
      Original BinHex-encoded StuffIt archive of Damage Incorporated Demonstration
      Version (18,006,011 bytes, SHA-256
      f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/damage-incorporated-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7897
    rights_holder: MacSoft / WizardWorks Group, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable MacSoft Damage
      Incorporated Demonstration Version.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing the first single-player
      mission (Operation: White Night) with the 3D outdoor compound, M16 Assault Rifle
      / M203 Grenade Launcher, and full tactical squad HUD, with no Classic Mac menu
      bar, window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
- https://github.com/benletchford/systemless/issues/7897
---

Damage Incorporated Demo is the 1997 demonstration version of Paranoid
Productions' tactical first-person shooter published by MacSoft on Bungie's
Marathon 2 engine. Command a fire team of Marines across three single-player
missions and one network level while coordinating squad orders in real-time 3D
combat.
