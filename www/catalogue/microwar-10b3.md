---
id: microwar-10b3
kind: game
title: MicroWar 1.0b3
summary: >-
  1998 classic Macintosh PowerPC Space Invaders-style arcade game by MadDog
  pitting a Macintosh against advancing waves of MS-DOS PCs with Motorola
  saucers dropping 68000 bonus chips.
developer: Pierre-Alain (MadDog)
publisher: MadDog
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 6a8b15b25
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mwar.hqx archive on
      PowerPC (µWar 1.0b3/µWar). Verifies booting to the full-screen µWar
      title screen, clicking through to the Rebels High Scores menu, clicking
      Play to enter active gameplay, moving the Macintosh ship left and right
      with arrow keys, and firing projectiles at the advancing MS-DOS PC
      horde with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8811
runtime:
  executable_path: µWar 1.0b3/µWar
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mwar.hqx
    expected_sha256: 15b7c95e98d8c5763b30290ded715eb149ea04690fda09190bdf43bbd6f0599d
    expected_size: 1591322
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mwar.hqx
    - https://github.com/benletchford/systemless/issues/8811
    license: Freeware (freely redistributable)
    rights_holder: Pierre-Alain (MadDog)
    permission: >-
      Submitted directly by the author Pierre-Alain (maddog.prod@altavista.net)
      to the Info-Mac archive as freely redistributable freeware.
    notes: >-
      Original BinHex archive mwar.hqx (1,591,322 bytes, SHA-256
      15b7c95e98d8c5763b30290ded715eb149ea04690fda09190bdf43bbd6f0599d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/microwar-10b3/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8811
    license: Freeware (freely redistributable)
    rights_holder: Pierre-Alain (MadDog)
    permission: >-
      Captured from the unchanged mwar.hqx archive running in Systemless.
---

![MicroWar 1.0b3 gameplay](incoming/microwar-10b3/screenshot.png)

**MicroWar 1.0b3** (µWar) is a 1998 PowerPC Space Invaders-style arcade game by
MadDog set in the microcomputer wars. Pilot a Macintosh across the bottom of
the screen with the arrow keys, fire at the advancing hordes of MS-DOS PC
clones, and collect Apple and Motorola bonuses while dodging Microsoft and
Intel death marks.
