---
id: heart-quest-10
kind: game
title: HeartQuest 1.0
summary: >-
  1999 classic Macintosh non-violent arcade game by Ingemar Ragnemalm and demo
  of the Sprite Animation Toolkit, where you guide a butterfly to collect
  spinning hearts across bonus-level stages.
developer: Ingemar Ragnemalm
publisher: Ingemar Ragnemalm
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: bc5158358
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx
      archive on PowerPC. Selects HeartQuest(fat) 1.0, renders the landscape
      playfield and menus cleanly, starts a new game via Game -> New game,
      clicks to begin Level 1, and steers the butterfly with mouse movement
      while hearts animate and the Bonus counter counts down (250 -> 210 ->
      170) across 350 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8898
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: bc5158358
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx
      archive on Classic 68K. Starts a new game via Game -> New game, clicks
      to begin Level 1, and verifies active butterfly steering, spinning
      hearts, and Bonus countdown (250 -> 170) across 350 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8898
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/heart-quest-10.hqx
    expected_sha256: 180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89
    expected_size: 167516
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/heart-quest-10.hqx
    - https://github.com/benletchford/systemless/issues/8898
    license: Shareware (freely redistributable unmodified)
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Submitted directly by author Ingemar Ragnemalm (ingemar@isy.liu.se) to
      the Info-Mac public software archive on 20 August 1999 for free
      redistribution as part of Shareware Pack #1 and Sprite Animation Toolkit.
    notes: >-
      Original BinHex archive heart-quest-10.hqx (167,516 bytes, SHA-256
      180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89),
      containing the HeartQuest(fat) 1.0 68K/PowerPC fat binary.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/heart-quest-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8898
    license: Shareware (freely redistributable unmodified)
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Captured from the unchanged heart-quest-10.hqx archive running in
      Systemless.
---

![HeartQuest 1.0 gameplay](incoming/heart-quest-10/screenshot.png)

**HeartQuest 1.0** is a 1999 classic Macintosh non-violent arcade game by
Ingemar Ragnemalm and the flagship demonstration of the Sprite Animation
Toolkit. Guide a butterfly across a scenic landscape to collect spinning hearts
and earn bonus points across levels.
