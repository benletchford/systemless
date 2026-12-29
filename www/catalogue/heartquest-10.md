---
id: heartquest-10
kind: game
title: HeartQuest 1.0
summary: >-
  Classic Macintosh non-violent color arcade game by Ingemar Ragnemalm (demo of
  the Sprite Animation Toolkit) where you guide a butterfly to collect spinning
  hearts across scenic levels.
developer: Ingemar Ragnemalm
publisher: Ingemar Ragnemalm
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
aliases:
- /heart-quest-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: e1daea343
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx fat binary
      archive on PowerPC at 800x600. Boots cleanly to the outdoor playfield, starts
      Level 1 via Game -> New game, enters active fullscreen gameplay on click with
      animated spinning hearts, ticks Bonus from 250 to 200, and steers the butterfly with
      mouse movement across 285 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8432
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: e1daea343
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx fat binary
      archive on Classic 68K at 800x600. Boots cleanly, starts Level 1 via Game -> New
      game, enters active fullscreen gameplay on click with animated spinning hearts,
      ticks Bonus from 250 to 200, and steers the butterfly with mouse movement across
      285 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8432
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
runtime:
  executable_path: HeartQuest 1.0 Folder/HeartQuest(fat) 1.0
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89
    size_bytes: 167516
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/heart-quest-10.hqx
    - https://github.com/benletchford/systemless/issues/8432
    - https://github.com/benletchford/systemless/issues/8898
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: 'Classic Macintosh shareware arcade game submitted directly by the author (Ingemar
      Ragnemalm) to the public Info-Mac archive as part of Shareware Pack #1 for free redistribution.'
    notes: Original BinHex-encoded StuffIt archive heart-quest-10.hqx (167,516 bytes, SHA-256
      180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89) containing the fat binary
      HeartQuest 1.0 Folder/HeartQuest(fat) 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f66ce6199233ed3d3b3f773abcb9d38f25caa0c9d6398df8f9622260e7140384
    size_bytes: 218950
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8432
    license: Shareware
    rights_holder: Ingemar Ragnemalm
    permission: Captured from the unchanged heart-quest-10.hqx archive running in Systemless.
- id: capture-heart-quest-10
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/heartquest-10/heart-quest-10.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8898
    license: Shareware (freely redistributable unmodified)
    rights_holder: Ingemar Ragnemalm
    permission: Captured from the unchanged heart-quest-10.hqx archive running in Systemless.
---

![HeartQuest 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/f6/f66ce6199233ed3d3b3f773abcb9d38f25caa0c9d6398df8f9622260e7140384.png)

**HeartQuest 1.0** is a classic non-violent color Macintosh arcade game by
Ingemar Ragnemalm and the flagship demonstration of his Sprite Animation
Toolkit. Guide the butterfly with the mouse to collect spinning hearts while
avoiding hazards across scenic levels and bonus rounds.
