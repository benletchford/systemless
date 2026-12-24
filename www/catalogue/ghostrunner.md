---
id: ghostrunner
kind: game
title: Ghostrunner
summary: >-
  Fast-paced 1999 Classic Macintosh arcade action game where you race across
  rolling hills to vaporize green ghosts within 60 seconds using inertial
  velocity controls.
developer: J. D. Anoved
publisher: J. D. Anoved
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: Ghostrunner
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: ecff6a337
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ghost-runner.hqx archive
      on 68K (Ghostrunner). Boots cleanly to the title screen, enters active
      play on clicking play, responds to 4 and 6 velocity keys across the
      terrain, increments Caught to 7, and counts down Time Remaining across
      490 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8958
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
    - https://github.com/benletchford/systemless/issues/8958
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: J. D. Anoved
    permission: >-
      Author-submitted freeware uploaded directly to the Info-Mac archive
      (jd_anoved@yahoo.com).
    notes: >-
      Original BinHex-encoded archive ghost-runner.hqx (88,373 bytes, SHA-256
      20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2),
      containing Ghostrunner 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ghostrunner/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8958
    license: Freeware (Author-submitted to Info-Mac)
    rights_holder: J. D. Anoved
    permission: >-
      Captured from the unchanged ghost-runner.hqx archive running in
      Systemless.
---

![Ghostrunner gameplay](incoming/ghostrunner/screenshot.png)

**Ghostrunner** is a 1999 Classic Macintosh arcade action game. Control your
runner's velocity with the `4` and `6` keys (click to pause) and race across
the hills to vaporize as many green ghosts as possible within 60 seconds.
