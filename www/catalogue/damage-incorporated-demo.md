---
id: damage-incorporated-demo
kind: game
title: Damage Incorporated Demo
summary: >-
  Classic Macintosh 3D tactical first-person shooter by Paranoid Productions
  and MacSoft, built on Bungie's Marathon 2 engine, where you command a squad
  of Marines across four playable demo missions.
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
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: fc954f759
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged damage-inc-demo.hqx
      archive on PowerPC (Damage Incorporated Demo/Damage Incorporated Demo).
      Verifies title screen, main menu, Operation: White Night mission
      briefing, Select Fire Team dialog, live 3D first-person gameplay,
      forward movement, and M16 weapon firing with ammo decrement across 800
      frontend ticks (800 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8464
runtime:
  executable_path: Damage Incorporated Demo/Damage Incorporated Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
    expected_sha256: f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3
    expected_size: 18006011
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
    - https://github.com/benletchford/systemless/issues/8464
    license: Freeware demo
    rights_holder: WizardWorks Group, Inc. / MacSoft
    permission: >-
      Official demonstration version submitted by MacSoft (info@macsoft.com) to
      the public Info-Mac archive. The bundled Read This header explicitly
      permits free redistribution of the unaltered demonstration archive.
    notes: >-
      Original BinHex archive damage-inc-demo.hqx (18,006,011 bytes, SHA-256
      f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3)
      containing the fat PPC/68K Damage Incorporated Demo executable and its
      companion map, physics, shapes, and sound files.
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
    - https://github.com/benletchford/systemless/issues/8464
    license: Freeware demo
    rights_holder: WizardWorks Group, Inc. / MacSoft
    permission: >-
      Captured from the unchanged damage-inc-demo.hqx archive running in
      Systemless.
---

![Damage Incorporated Demo gameplay](incoming/damage-incorporated-demo/gameplay.png)

**Damage Incorporated Demo** is a classic Macintosh 3D tactical first-person
shooter by Paranoid Productions and MacSoft, built on Bungie's Marathon 2
engine. Lead a fire team of Marines through four playable demo missions—three
single-player operations and one network map—issuing squad orders while
fighting through real-time 3D environments.
