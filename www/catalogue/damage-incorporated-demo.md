---
id: damage-incorporated-demo
kind: game
title: Damage Incorporated Demo
summary: >-
  Classic Macintosh 3D squad-based tactical first-person shooter demo by
  Paranoid Productions and MacSoft, built on the Marathon 2 engine.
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
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 9e3dc36bd
    architecture: ppc
    environment: "Native headless ci-test replay of the unchanged Damage Incorporated Demo BinHex archive (Damage Incorporated Demo/Damage Incorporated Demo) on PowerPC at 8-bit color depth. Boots cleanly to the title splash screen, advances to the main menu, starts Operation: White Night, navigates the mission briefing and Select Fire Team dialog (Duke and Carnage), and enters 3D first-person tactical gameplay responding to movement (Numpad 8) and weapon fire (Space) across 690 frontend ticks (690 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7978
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 9e3dc36bd
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Damage Incorporated Demo BinHex archive (Damage Incorporated Demo/Damage Incorporated Demo) on Classic 68K at 8-bit color depth. Passes the identical 690-frontend-tick (1,290-guest-tick) gameplay replay through splash, main menu, mission briefing, fire team selection, and 3D movement/firing with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7978
runtime:
  executable_path: Damage Incorporated Demo/Damage Incorporated Demo
  screen_depth: 8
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
    - https://github.com/benletchford/systemless/issues/7978
    license: Freeware
    rights_holder: WizardWorks Group, Inc.
    permission: "Official MacSoft Info-Mac submission (From: info@macsoft.com) explicitly grants permission to distribute the Demonstration Version freely by any means, unaltered and with the Read This file included."
    notes: >-
      Original BinHex-encoded Macintosh demonstration archive containing Damage
      Incorporated Demo/Damage Incorporated Demo (18,006,011 bytes, SHA-256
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
    - https://github.com/benletchford/systemless/issues/7978
    rights_holder: WizardWorks Group, Inc.
    permission: >-
      Fresh Systemless capture from the freely redistributable Damage
      Incorporated Demonstration Version.
    notes: >-
      640-by-480 content-only PowerPC 8-bit gameplay capture from Operation:
      White Night showing the 3D first-person viewport, M16/M203 HUD, and
      squad command bar (Duke and Carnage), excluding emulator letterboxing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
- https://github.com/benletchford/systemless/issues/7978
---

Damage Incorporated is a 1997 classic Macintosh 3D squad-based tactical
first-person shooter developed by Paranoid Productions and published by MacSoft
(WizardWorks Group), built on Bungie's Marathon 2 engine.

![Damage Incorporated Demo gameplay](incoming/damage-incorporated-demo/gameplay.png)

Command a fire team of Marines through four demonstration levels (three
single-player missions and one network level), issuing squad orders while
fighting through 3D environments.
