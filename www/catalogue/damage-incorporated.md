---
id: damage-incorporated
kind: game
title: Damage Incorporated Demo
summary: >-
  Lead a fire team through close-quarters missions where every order competes
  with the next burst of gunfire.
developer: Paranoid Productions
publisher: MacSoft
year: 1997
architectures:
- 68k
- ppc
default_architecture: 68k
category: FPS
aliases:
- /damage-incorporated-demo
launch_enabled: true
native:
  enabled: false
  edition: "Four-level demo"
  limits: "Three single-player levels and one network level. Distributed unchanged with the original Read This notice."
compatibility:
  status: playable
  verified:
  - date: 2026-09-15
    tester: Catalogue maintainer
    systemless_version: 0.41.2
    architecture: 68k
    environment: Deterministic headless framebuffer run from the original BinHex archive
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/1981
  - date: 2026-09-28
    tester: Catalogue maintainer
    systemless_version: 0.65.1
    architecture: 68k
    environment: >-
      Release-mode Chrome browser preview with the exact checksum-matched hosted
      BinHex demo; New, Done and Move It Out reached the first-person mission
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3198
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
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3
    size_bytes: 18006011
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://info-mac.org/viewtopic.php?t=4329
    - https://ftp.lip6.fr/pub/mac/info-mac/_Game/arc/damage-inc-demo.hqx
    - https://www.paranoidproductions.com/damage/
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/damage-inc-demo.hqx
    - https://github.com/benletchford/systemless/issues/8464
    license: Damage Incorporated demonstration redistribution grant
    rights_holder: MacSoft and WizardWorks Group, Inc.
    permission: The Info-Mac submission and bundled Read This document permit the demo to be distributed
      freely by any means and to anyone, provided it remains unaltered and the Read This file
      stays with it.
    notes: This unchanged 18,006,011-byte Info-Mac BinHex submission was retrieved independently
      on 2026-09-15. It has SHA-256 f899ad2b6cce7489975e9499e5a3faa1cbb74f786cf862b733b266a06013c4a3
      and retains its distribution notice, original StuffIt archive, application, Read This document,
      maps, shapes, images, sounds and voices. Official demonstration version submitted by MacSoft
      (info@macsoft.com) to the public Info-Mac archive. The bundled Read This header explicitly
      permits free redistribution of the unaltered demonstration archive.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9d28a16580fcc3ed236dc280fdd8cb2a9ba57a30f2c3cb5b512282c48dab5114
    size_bytes: 105020
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless.org/issues/142
    permission: >-
      Original screenshot captured for this catalogue at the maintainer's request.
      Underlying game artwork remains the property of its rights holders.
    notes: >-
      Fresh gameplay capture made from the unchanged archive on 2026-09-15. The
      800x600 framebuffer was cropped to the 640x448 game surface, removing only unrelated
      black margins; no game pixels were altered.
- id: capture-damage-incorporated-demo
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/damage-incorporated/damage-incorporated-demo.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8464
    license: Freeware demo
    rights_holder: WizardWorks Group, Inc. / MacSoft
    permission: Captured from the unchanged damage-inc-demo.hqx archive running in Systemless.
references:
- https://info-mac.org/viewtopic.php?t=4329
- https://www.paranoidproductions.com/games.html
- https://www.paranoidproductions.com/damage/
---

## Operation: White Night

![Damage Incorporated gameplay](https://assets.systemless.org/catalogue/media/sha256/9d/9d28a16580fcc3ed236dc280fdd8cb2a9ba57a30f2c3cb5b512282c48dab5114.png)

The rifle points down a narrow approach, but the lower half of the screen tells
the larger story. Duke and Carnage are waiting on orders. A number key can call
the whole fire team, send them to a navigation point, change formation or tell
them to hold while you scout ahead. Damage Incorporated borrows the immediacy of
a Marathon firefight, then makes responsibility for several other people part of
the pressure.

Its first mission begins under a hard blue night sky with a fenced compound in
the distance. The route looks simple until movement, ammunition and squad
position all demand attention at once. The command console never lets the game
become a solitary corridor shoot; even a quiet stretch is a chance to bring the
team back together before the next door.

To enter the first mission, choose New, finish the Operation: White Night
briefing with Done, then accept the default fire team with Move It Out.

## Four demo missions

MacSoft's demonstration contains three single-player operations and one network
map. Its Info-Mac submission is unusually plain about sharing: distribute it by
any means, to anyone, so long as the package stays unaltered and its Read This
document remains inside. The catalogue therefore keeps the complete BinHex file
exactly as submitted, including the nested StuffIt archive that Systemless opens
at launch.
