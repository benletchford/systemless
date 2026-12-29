---
id: infinity-quest-ii-demo
kind: game
title: "Infinity Quest II Demo"
summary: >-
  Classic Macintosh 68K fantasy action and strategy dungeon game by Yves
  Meynard, demo edition with the Boot Camp 2 and Nightmare 2 level sets.
developer: Yves Meynard
publisher: Yves Meynard
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: d79753c99
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged iq-2-demo.hqx archive on
      Classic 68K at 800x600. Displays the Infinity Quest II title screen, opens
      Boot Camp 2 via File -> Open a game file, starts Game -> New Game,
      advances into Level 1 with full 256-color dungeon rendering and HUD
      (Score 0, Life 500), and runs cleanly across 650 frontend ticks (1,174
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9127
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/iq-2-demo.hqx
    expected_sha256: 291e155015ca2bd4797d509fff8bc65972a02ae8691b077cc9ff7fd91735c753
    expected_size: 1020322
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/iq-2-demo.hqx
    - https://github.com/benletchford/systemless/issues/9127
    license: Shareware Demo (Info-Mac)
    rights_holder: Yves Meynard
    permission: >-
      Author-submitted classic Macintosh shareware demo
      (From: ymeynard@globetrotter.qc.ca, Yves Meynard) distributed via the
      Info-Mac Archive with intact demo archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive iq-2-demo.hqx (1,020,322 bytes, SHA-256
      291e155015ca2bd4797d509fff8bc65972a02ae8691b077cc9ff7fd91735c753)
      containing the 68K Macintosh application Infinity Quest II Demo and its
      accompanying Boot Camp 2 and Nightmare 2 level files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/infinity-quest-ii-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9127
    license: Shareware Demo (Info-Mac)
    rights_holder: Yves Meynard
    permission: >-
      Captured from the unchanged iq-2-demo.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 512x322 gameplay screenshot of Infinity Quest II Demo
      showing Boot Camp 2 Level 1 with dungeon tiles, doors, gems, and HUD.
---

**Infinity Quest II Demo** is a classic Macintosh 68K fantasy action and
strategy game by **Yves Meynard**, submitted to the Info-Mac Archive as the
expanded sequel to *Infinity Quest*.

Open **Boot Camp 2** or **Nightmare 2** from the **File** menu, then select
**Game -> New Game** to explore tile-based dungeons, unlock doors, and collect
treasure.

![Infinity Quest II Demo gameplay](incoming/infinity-quest-ii-demo/screenshot.png)
