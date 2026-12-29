---
id: ghostrunner
kind: game
title: Ghostrunner 1.0
summary: >-
  1998 classic Macintosh arcade action game by Jim D (Anoved) where you race
  across a rolling hillside to vaporize green ghosts within 60 seconds.
developer: Jim D (Anoved)
publisher: Jim D (Anoved)
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /ghostrunner-1-0
- /ghostrunner-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 95a2b1a96
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ghost-runner.hqx archive
      on 68K. Verifies title screen rendering (about/play/quit), directions
      screen, starting gameplay via play, controlling runner velocity with the
      6 (right) and 4 (left) keys, catching ghosts (Caught incrementing 0 -> 1
      -> 2), and timer countdown (Time Remaining decrementing), with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8862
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ghost-runner.hqx
    - https://github.com/benletchford/systemless/issues/8862
    - https://github.com/benletchford/systemless/issues/9084
    - https://github.com/benletchford/systemless/issues/8565
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Jim D (Anoved)
    permission: Submitted directly by the author (jd_anoved@yahoo.com) to the Info-Mac archive
      for public freeware distribution on 1998-03-25.
    notes: Original BinHex archive ghost-runner.hqx (88,373 bytes, SHA-256 20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2).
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
    - https://github.com/benletchford/systemless/issues/8862
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Jim D (Anoved)
    permission: >-
      Captured from the unchanged ghost-runner.hqx archive running in
      Systemless.
- id: capture-ghostrunner-1-0
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ghostrunner/ghostrunner-1-0.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9084
    license: Freeware (J.D. / Anoved / Info-Mac)
    rights_holder: J.D. (Anoved)
    permission: Captured from the unchanged ghost-runner.hqx archive running in Systemless on
      68K.
    notes: Content-only 500x150 gameplay screenshot of Ghostrunner 1.0 showing the runner, animated
      green ghosts, hilly terrain, and countdown timer.
- id: capture-ghostrunner-10
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ghostrunner/ghostrunner-10.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8565
    license: Freeware (Info-Mac distribution)
    rights_holder: Jim DeVona
    permission: Captured from the unchanged ghost-runner.hqx archive running in Systemless.
---

![Ghostrunner 1.0 gameplay](incoming/ghostrunner/screenshot.png)

**Ghostrunner 1.0** is a 1998 classic Macintosh arcade action game by Jim D
(Anoved). Use the `4` and `6` keys to control your runner's horizontal
velocity across a rolling hillside and vaporize as many green ghosts as
possible within 60 seconds, clicking to pause at any time.
