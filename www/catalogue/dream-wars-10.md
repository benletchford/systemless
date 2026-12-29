---
id: dream-wars-10
kind: game
title: Dream Wars! 1.0
summary: >-
  1998 classic Macintosh 68K shareware action game by John Butler (Monkey Farm
  Software) featuring 40 levels, 8 bosses, and 15 weapons across four playable
  stages in Dream Land.
developer: John Butler
publisher: Monkey Farm Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: b2bd6fe2d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged dreamwars.hqx archive on
      68K. Verifies clean startup through the dedication splash and asset
      loading bar to the animated title screen, clicking START into the 4-stage
      select screen, entering Stage 1 gameplay with live HUD (lives, hearts,
      score), enemies, and power-ups, and moving the player character with
      Right Arrow with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8571
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/dreamwars.hqx
    expected_sha256: 57e4ab4fa1df14ef56828d01e101d20a2b340f10a8f8c23287ff8284e93d9bb2
    expected_size: 8125000
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/dreamwars.hqx
    - https://github.com/benletchford/systemless/issues/8571
    license: Shareware (Info-Mac distribution)
    rights_holder: John Butler / Monkey Farm Software
    permission: >-
      Submitted directly by the author (monkeyFarm@kagi.com) to the Info-Mac
      Archive for public shareware distribution.
    notes: >-
      Original BinHex archive dreamwars.hqx (8,125,000 bytes, SHA-256
      57e4ab4fa1df14ef56828d01e101d20a2b340f10a8f8c23287ff8284e93d9bb2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/dream-wars-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8571
    license: Shareware (Info-Mac distribution)
    rights_holder: John Butler / Monkey Farm Software
    permission: >-
      Captured from the unchanged dreamwars.hqx archive running in Systemless.
---

![Dream Wars! 1.0 gameplay](incoming/dream-wars-10/gameplay.png)

**Dream Wars! 1.0** is a 1998 68K classic Macintosh shareware action game by
John Butler (Monkey Farm Software). Trapped in Dream Land, you battle through
four selectable stages—each with 10 levels and a boss—using 15 weapons against
a variety of animated enemies and hazards.
