---
id: sword-dream-3d
kind: game
title: "Sword Dream 3D"
summary: >-
  Classic Macintosh 3D first-person fantasy role-playing adventure system by
  Luca Accomazzi featuring texture-mapped corridors, narrative transcript and
  description windows, and an included tutorial scenario.
developer: Luca Accomazzi
publisher: Luca Accomazzi
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Role-Playing
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: c7fec05de
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged sword-dream-3d.hqx archive
      on PowerPC at 800x600 8-bit color. Boots cleanly to the splash screen,
      dismisses the shareware dialog via Evaluation, opens the bundled tutorial
      scenario (Open me) via Standard File, renders the Transcript, Description,
      and 3D viewport windows, and rotates and moves forward with keys 9 and 8
      while advancing the in-game clock (08:00 to 08:05 Rainuary 1, 1200 A.F.)
      across 420 frontend ticks (420 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9175
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: c7fec05de
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sword-dream-3d.hqx archive
      on Classic 68K at 800x600 8-bit color. Completes the same splash,
      Evaluation, Standard File scenario load, and 3D movement sequence across
      420 frontend ticks (1020 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9175
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sword-dream-3d.hqx
    expected_sha256: 31016b964fb9c402e9cb5b5306a69b2536ad50a8f00a2f6d926ffdb5265cfd9e
    expected_size: 1452389
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/sword-dream-3d.hqx
    - https://github.com/benletchford/systemless/issues/9175
    license: Shareware (Info-Mac)
    rights_holder: Luca Accomazzi
    permission: >-
      Author-submitted shareware release to the Info-Mac Archive by Luca
      Accomazzi (akko@enter.it), freely redistributable as the intact
      unregistered shareware package.
    notes: >-
      Original BinHex-encoded archive sword-dream-3d.hqx (1,452,389 bytes,
      SHA-256 31016b964fb9c402e9cb5b5306a69b2536ad50a8f00a2f6d926ffdb5265cfd9e)
      containing the fat PowerPC/68K Macintosh application Sword Dream 3D and
      its bundled tutorial scenario.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sword-dream-3d/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9175
    license: Shareware (Info-Mac)
    rights_holder: Luca Accomazzi
    permission: >-
      Captured from the unchanged sword-dream-3d.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x580 screenshot of Sword Dream 3D running on PowerPC
      showing the Transcript, Description, and 3D viewport windows during
      exploration of the bundled tutorial scenario.
---

**Sword Dream 3D** is a classic Macintosh 3D first-person fantasy role-playing
adventure system created by **Luca Accomazzi** in 1997.

Click past the opening splash screen, choose **Evaluation**, and open the
bundled tutorial scenario (**Open me**). Use the **numeric keypad** (or keys
**7**, **8**, and **9**) to turn and move through the 3D corridors while
reading location details in the Description and Transcript windows.

![Sword Dream 3D](incoming/sword-dream-3d/screenshot.png)
