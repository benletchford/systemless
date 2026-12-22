---
id: seadreams-111
kind: game
title: SeaDreams 1.1.1
summary: >-
  Classic Macintosh SuperCard point-and-click underwater adventure where you
  fall overboard onto the sunken Titanic and explore a pirate-haunted maze to
  find hidden treasure.
developer: J. Zack
publisher: J. Zack
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 23770c092
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sea-dreams-111.hqx
      archive on Classic 68K. Verifies clean startup to the Titanic title
      screen, clicking Begin through the hammock-dream and overboard-fall intro
      sequence into the dark ship-hold scene, and clicking the highlighted
      hotspot to trigger the in-game adventure dialog across 1,070 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8680
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/sea-dreams-111.hqx
    expected_sha256: 2c2dbdbc0a47a4b3e502879d98ca7283bf1cc8c1ee6a1e35167d2adc637ef595
    expected_size: 2998927
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/sea-dreams-111.hqx
    - https://github.com/benletchford/systemless/issues/8680
    license: Freeware (Info-Mac distribution)
    rights_holder: J. Zack
    permission: >-
      Submitted directly by the author (jzack@suffolk.lib.ny.us) for public
      distribution via the Info-Mac Archive (game/adv/sea-dreams-111.hqx).
    notes: >-
      Original BinHex archive sea-dreams-111.hqx (2,998,927 bytes, SHA-256
      2c2dbdbc0a47a4b3e502879d98ca7283bf1cc8c1ee6a1e35167d2adc637ef595)
      containing the SeaDreams 1.1.1 SuperCard 68K standalone application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/seadreams-111/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8680
    license: Freeware (Info-Mac distribution)
    rights_holder: J. Zack
    permission: >-
      Captured from the unchanged sea-dreams-111.hqx archive running in
      Systemless.
---

![SeaDreams 1.1.1 gameplay](incoming/seadreams-111/gameplay.png)

**SeaDreams 1.1.1** is a classic Macintosh SuperCard point-and-click adventure
game (1998). After falling overboard in a dream, you find yourself stranded on
the sunken Titanic—now haunted by scurvy pirates—and must navigate its maze of
rooms and underwater caves to uncover their hidden treasure.
