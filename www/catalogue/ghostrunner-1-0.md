---
id: ghostrunner-1-0
kind: game
title: "Ghostrunner 1.0"
summary: >-
  Classic 68K Macintosh side-view arcade game where you race across hilly
  terrain to vaporize as many animated green ghosts as possible before time
  runs out.
developer: J.D. (Anoved)
publisher: J.D. (Anoved)
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "Ghostrunner"
  screen_size:
  - 640
  - 480
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 97bb87083
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ghost-runner.hqx archive
      on 68K at 640x480 (Ghostrunner). Boots to the Ghostrunner title screen
      (about / play / quit), clicks play to enter the timed arcade stage with
      animated green ghosts and hilly terrain, and advances live gameplay
      (Time Remaining counting down from 3540 to 3420 with sprites animating
      across the stage) across 245 frontend ticks (845 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9084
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ghost-runner.hqx
    - https://github.com/benletchford/systemless/issues/9084
    license: Freeware (J.D. / Anoved / Info-Mac)
    rights_holder: J.D. (Anoved)
    permission: >-
      Author-submitted classic Macintosh arcade game (From: jd_anoved@yahoo.com)
      distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive ghost-runner.hqx (88,373 bytes, SHA-256
      20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2)
      containing the 68K application Ghostrunner.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ghostrunner-1-0/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9084
    license: Freeware (J.D. / Anoved / Info-Mac)
    rights_holder: J.D. (Anoved)
    permission: >-
      Captured from the unchanged ghost-runner.hqx archive running in Systemless
      on 68K.
    notes: >-
      Content-only 500x150 gameplay screenshot of Ghostrunner 1.0 showing the
      runner, animated green ghosts, hilly terrain, and countdown timer.
---

**Ghostrunner 1.0** is a classic 68K Macintosh arcade game submitted to the
Info-Mac Archive by **J.D. (Anoved)**.

Players race across hilly terrain to catch and vaporize as many animated green
ghosts as possible before the countdown timer expires.

![Ghostrunner 1.0 gameplay](incoming/ghostrunner-1-0/screenshot.png)
