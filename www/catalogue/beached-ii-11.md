---
id: beached-ii-11
kind: game
title: Beached II 1.1
summary: >-
  1998 classic Macintosh tropical island survival strategy game by Marc Boxall
  in which shipwrecked survivors gather resources, manage hydration,
  nourishment and rest, and race to build a raft before a tornado strikes.
developer: Marc Boxall
publisher: Marc Boxall
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: ca1ed4668
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged beached-ii-11.hqx archive
      on PowerPC. Boots cleanly to the title dialog, advances through Game
      Options into the 256-color tropical island survival map, opens the Move
      menu, and executes Move -> Sleep (decrementing Moves left from 7 to 6)
      across 358 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8882
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: ca1ed4668
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged beached-ii-11.hqx archive
      on Classic 68K. Boots cleanly to the title dialog, advances through Game
      Options into the 256-color tropical island survival map, opens the Move
      menu, and executes Move -> Sleep (decrementing Moves left from 7 to 6)
      across 358 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8882
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/beached-ii-11.hqx
    expected_sha256: e1086aab265c58d4bf6549a206e8d59d8b57efe6060959cd3803f9963c9af185
    expected_size: 409760
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/beached-ii-11.hqx
    - https://github.com/benletchford/systemless/issues/8882
    license: Shareware (submitted to Info-Mac)
    rights_holder: Marc Boxall
    permission: >-
      Submitted by author Marc Boxall to the Info-Mac archive for public
      shareware distribution.
    notes: >-
      Original BinHex archive beached-ii-11.hqx (409,760 bytes, SHA-256
      e1086aab265c58d4bf6549a206e8d59d8b57efe6060959cd3803f9963c9af185),
      containing the fat PowerPC and Classic 68K Beached II 1.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/beached-ii-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8882
    license: Shareware (submitted to Info-Mac)
    rights_holder: Marc Boxall
    permission: >-
      Captured from the unchanged beached-ii-11.hqx archive running in
      Systemless.
---

![Beached II 1.1 gameplay](incoming/beached-ii-11/screenshot.png)

**Beached II 1.1** is a 1998 classic Macintosh tropical island survival
strategy game by Marc Boxall. Shipwrecked with two computer-controlled
survivors, you must gather resources, manage hydration, nourishment and rest,
and build a raft before a tornado hits the island.
