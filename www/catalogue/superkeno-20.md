---
id: superkeno-20
kind: game
title: SuperKeno 2.0
summary: >-
  Classic 1996 Macintosh Keno casino game by Alexandre Trottier (EasySoft
  Creations), featuring an 80-number board, multiple pay tables, auto-pick,
  game statistics, and Multi Keno.
developer: Alexandre Trottier
publisher: EasySoft Creations
year: 1996
architectures:
- ppc
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: c6ee542b2
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged superkeno-20.hqx archive
      on PowerPC. Launches cleanly to the EasySoft Creations splash screen,
      dismisses the startup notices, opens the 1-80 Keno board (CASH 250,
      CREDIT 50, BET 1), marks numbers via AUTO PICK, and plays a full 20-ball
      draw via PLAY (deducting 1 credit and registering 2 hits on the pay
      table) across 445 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8927
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/superkeno-20.hqx
    expected_sha256: b810e6bff428d7b2a0c1be12202367b495f224b7c43dfb3537f977bd6be44805
    expected_size: 1149339
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/superkeno-20.hqx
    - https://github.com/benletchford/systemless/issues/8927
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Alexandre Trottier (EasySoft Creations)
    permission: >-
      Author-submitted shareware uploaded directly to the Info-Mac archive by
      Alexandre Trottier (alexandre.trottier@videotron.ca) for public
      distribution.
    notes: >-
      Original BinHex archive superkeno-20.hqx (1,149,339 bytes, SHA-256
      b810e6bff428d7b2a0c1be12202367b495f224b7c43dfb3537f977bd6be44805),
      containing the SuperKeno 2.0 fat PowerPC/68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/superkeno-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8927
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Alexandre Trottier (EasySoft Creations)
    permission: >-
      Captured from the unchanged superkeno-20.hqx archive running in
      Systemless.
---

![SuperKeno 2.0 gameplay](incoming/superkeno-20/screenshot.png)

**SuperKeno 2.0** is a classic 1996 Macintosh Keno game by Alexandre Trottier
(EasySoft Creations). Pick your numbers manually or use Auto Pick, adjust your
bet, and watch the 20-ball draw play out across an 80-number casino board with
customizable pay tables and detailed statistics.
