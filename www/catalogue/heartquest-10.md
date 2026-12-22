---
id: heartquest-10
kind: game
title: HeartQuest 1.0
summary: >-
  Non-violent classic Macintosh arcade game by Ingemar Ragnemalm where you
  guide a butterfly through a forest clearing to collect floating hearts while
  avoiding bouncing springs, showcasing the Sprite Animation Toolkit.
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
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 23770c092
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx fat
      binary archive on PowerPC. Verifies clean startup to the color forest
      playfield, starting a new game via the Game menu, clicking to begin
      active play, guiding the butterfly with the mouse to collect a heart
      (Score 0 -> 10) while the Bonus timer counts down across 280 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8678
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 23770c092
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged heart-quest-10.hqx fat
      binary archive on Classic 68K. Verifies clean startup, starting a new
      game via the Game menu, clicking to begin active play, and moving the
      butterfly with the mouse while hearts and springs animate and the Bonus
      timer counts down across 280 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8678
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/heart-quest-10.hqx
    expected_sha256: 180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89
    expected_size: 167516
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/heart-quest-10.hqx
    - https://github.com/benletchford/systemless/issues/8678
    license: Shareware (Info-Mac distribution)
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Submitted directly by Ingemar Ragnemalm (ingemar@isy.liu.se) for public
      shareware distribution via the Info-Mac Archive
      (game/arc/heart-quest-10.hqx).
    notes: >-
      Original BinHex archive heart-quest-10.hqx (167,516 bytes, SHA-256
      180821ff0731e4831f5346822c0eba72357072760dcdad6cbc928f2713485c89)
      containing the HeartQuest 1.0 fat binary (PowerPC and Classic 68K).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/heartquest-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8678
    license: Shareware (Info-Mac distribution)
    rights_holder: Ingemar Ragnemalm
    permission: >-
      Captured from the unchanged heart-quest-10.hqx archive running in
      Systemless.
---

![HeartQuest 1.0 gameplay](incoming/heartquest-10/gameplay.png)

**HeartQuest 1.0** is a non-violent classic Macintosh arcade game by Ingemar
Ragnemalm (1999), originally created as the flagship demo of his Sprite
Animation Toolkit. Guide a butterfly with the mouse through a colorful forest
clearing, collecting floating hearts before the bonus timer runs out while
dodging bouncing springs across progressively faster levels and bonus rounds.
