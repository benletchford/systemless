---
id: ghostrunner-10
kind: game
title: Ghostrunner 1.0
summary: >-
  1998 classic Macintosh 68K freeware arcade game by Jim DeVona (Anoved) where
  you race across rolling hills to vaporize as many green ghosts as possible in
  60 seconds.
developer: Jim DeVona
publisher: Anoved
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
    systemless_version: 263cb19e2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ghost-runner.hqx archive
      on 68K. Verifies clean startup to the title screen, opening the in-game
      Directions screen, starting a timed round via play, moving right and left
      with the 6 and 4 velocity keys, vaporizing ghosts (Caught: 4), and live
      Time Remaining countdown (3480 to 3330) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8565
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ghost-runner.hqx
    expected_sha256: 20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2
    expected_size: 88373
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ghost-runner.hqx
    - https://github.com/benletchford/systemless/issues/8565
    license: Freeware (Info-Mac distribution)
    rights_holder: Jim DeVona
    permission: >-
      Submitted directly by the author (jd_anoved@yahoo.com) to the Info-Mac
      Archive on 25 March 1998 for public distribution.
    notes: >-
      Original BinHex archive ghost-runner.hqx (88,373 bytes, SHA-256
      20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ghostrunner-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8565
    license: Freeware (Info-Mac distribution)
    rights_holder: Jim DeVona
    permission: >-
      Captured from the unchanged ghost-runner.hqx archive running in Systemless.
---

![Ghostrunner 1.0 gameplay](incoming/ghostrunner-10/gameplay.png)

**Ghostrunner 1.0** is a 1998 68K classic Macintosh freeware arcade game by Jim
DeVona (Anoved). Using the `4` and `6` keys to control your horizontal velocity,
you race back and forth across rolling hills to run over and vaporize as many
green ghosts as possible before the 60-second timer runs out.
