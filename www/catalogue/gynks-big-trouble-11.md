---
id: gynks-big-trouble-11
kind: game
title: Gynk's Big Trouble 1.1
summary: >-
  Classic 2001 color Macintosh shareware arcade game (Aspirin III) by Sebastian
  Brytting, where you guide Gynk through action-packed levels dodging spiked
  enemies and collecting aspirin pills.
developer: Sebastian Brytting
publisher: Sebastian Brytting
year: 2001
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
    systemless_version: 8aa5bffb1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gynks-big-trouble-11.hqx
      archive on classic 68K (Gynk's Big Trouble/Gynk's Big Trouble 1.1).
      Verifies booting to the shareware registration dialog, dismissing it with
      Return, starting Level 1 via Aspirin -> Start New Game..., and moving Gynk
      with the arrow keys while enemies animate across the playfield with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8541
runtime:
  executable_path: Gynk's Big Trouble/Gynk's Big Trouble 1.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/gynks-big-trouble-11.hqx
    expected_sha256: 4ec45f35113e5fb595f4d414413b01b409c914fa6bc245724d458bc1bac5d134
    expected_size: 1268893
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/gynks-big-trouble-11.hqx
    - https://github.com/benletchford/systemless/issues/8541
    license: Shareware (freely redistributable)
    rights_holder: Sebastian Brytting
    permission: >-
      Submitted directly by the author (Sebastian Brytting) to the Info-Mac
      archive on 6 January 2001 as $2 shareware ("This is Gynk's Big Trouble...
      Or Aspirin 3. ... Have fun! (The shareware fee is only $2)").
    notes: >-
      Original BinHex archive gynks-big-trouble-11.hqx (1,268,893 bytes, SHA-256
      4ec45f35113e5fb595f4d414413b01b409c914fa6bc245724d458bc1bac5d134).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gynks-big-trouble-11/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8541
    license: Shareware (freely redistributable)
    rights_holder: Sebastian Brytting
    permission: >-
      Captured from the unchanged gynks-big-trouble-11.hqx archive running in
      Systemless.
---

![Gynk's Big Trouble 1.1 gameplay](incoming/gynks-big-trouble-11/gameplay.png)

**Gynk's Big Trouble 1.1** (*Aspirin III*) is a 2001 color Macintosh shareware
arcade game by Sebastian Brytting. Guide Gynk across dark arenas, dodging spiked
enemies and hazards while collecting aspirin pills to advance through levels.
