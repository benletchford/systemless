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
    - https://github.com/benletchford/systemless/issues/8862
    license: Freeware (author-submitted to Info-Mac)
    rights_holder: Jim D (Anoved)
    permission: >-
      Submitted directly by the author (jd_anoved@yahoo.com) to the Info-Mac
      archive for public freeware distribution on 1998-03-25.
    notes: >-
      Original BinHex archive ghost-runner.hqx (88,373 bytes, SHA-256
      20db01f424e7b5e7df0790f60f522ad201d86cda61ad043fa5cfe21528b1bef2).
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
---

![Ghostrunner 1.0 gameplay](incoming/ghostrunner/screenshot.png)

**Ghostrunner 1.0** is a 1998 classic Macintosh arcade action game by Jim D
(Anoved). Use the `4` and `6` keys to control your runner's horizontal
velocity across a rolling hillside and vaporize as many green ghosts as
possible within 60 seconds, clicking to pause at any time.
