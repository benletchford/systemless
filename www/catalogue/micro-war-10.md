---
id: micro-war-10
kind: game
title: µWar 1.0
summary: >-
  Classic PowerPC Macintosh Space Invaders-style arcade parody by Mad Dog where
  players pilot a Macintosh against waves of MS-DOS PCs and Microsoft UFOs
  across Apple history.
developer: Mad Dog
publisher: Mad Dog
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
    systemless_version: acd75f8fc
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged micro-war-10-int.hqx
      archive on PowerPC (µWar 1.0 intl/µWar INTL PPC). Verifies the title
      screen, clicking Play, dismissing the 1984 trivia intro dialog (Go !),
      moving the Macintosh 128K left (Left Arrow), firing a rainbow Apple
      projectile (Space), and advancing the MS-DOS invader formation and
      Microsoft UFO across 300 frontend ticks (300 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8514
runtime:
  executable_path: µWar 1.0 intl/µWar INTL PPC
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/micro-war-10-int.hqx
    expected_sha256: da4372b1b8a937020e51b9f099b5cd0afe5ea7674065201e5c668eb1c9c24e7e
    expected_size: 2079586
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/micro-war-10-int.hqx
    - https://github.com/benletchford/systemless/issues/8514
    license: Freeware
    rights_holder: Mad Dog
    permission: >-
      Freeware by Mad Dog, distributed for public redistribution through the
      Info-Mac archive.
    notes: >-
      Original BinHex archive micro-war-10-int.hqx (2,079,586 bytes, SHA-256
      da4372b1b8a937020e51b9f099b5cd0afe5ea7674065201e5c668eb1c9c24e7e)
      containing the PowerPC µWar 1.0 International application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/micro-war-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8514
    license: Freeware
    rights_holder: Mad Dog
    permission: >-
      Captured from the unchanged micro-war-10-int.hqx archive running in Systemless.
---

![µWar 1.0 gameplay](incoming/micro-war-10/gameplay.png)

**µWar 1.0** (also known as **MicroWar**) is a classic PowerPC Macintosh
Space Invaders-style arcade parody by Mad Dog. Players pilot a classic
Macintosh against descending waves of MS-DOS PCs and Microsoft UFOs while
progressing through milestones in Apple history.
