---
id: galactica
kind: game
title: Galactica 1.1.2
summary: Explore star systems, build fleets and conquer the galaxy in this turn-based strategy
  game.
developer: Ed Zavada
publisher: Ed Zavada
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
aliases:
- /galactica-112
launch_enabled: true
category: Strategy
compatibility:
  status: playable
  verified:
  - date: "2026-12-11"
    tester: Catalogue maintainer
    systemless_version: 51db459e5
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Galactica 1.1.2 StuffIt
      shareware archive on PowerPC at 8-bit colour depth. Reaches the English Shareware
      Registration notice at tick 600; dismissing Not Yet, closing the Welcome and credits
      windows, clicking Begin Game in Game Setup, saving the new galaxy and logging in
      enters Turn 1 on the Sector View (System Endor, orbital display, Growth/Ships/Tech
      sliders). Clicking Next Turn advances to Turn 2 and completes construction of the
      starship Traveler at Endor (7.80, 7.00) with zero budget-exhausted frames across
      1,545 frontend and guest ticks. Browser qualification, 68K gameplay, full
      campaign completion, multiplayer and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7293
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 6d9a536dd
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged galactica-112.hqx archive
      on Classic 68K. Boots cleanly to the Shareware Registration dialog,
      dismisses it via Not Yet, dismisses the Welcome and credits windows,
      creates and saves a new single-player galaxy, logs in as player A,
      renders the Sector View and Procyon star system panel, and advances from
      Turn 1 to Turn 2 completing construction of starship Traveler at Procyon
      across 1,270 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8891
runtime:
  executable_path: Galactica 1.1.2/Galactica
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 06db3e41350751cf17cd3ea21d27e941213f49354755b2c67f2510de8fa0f03f
    size_bytes: 1093837
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/g/
    - https://www.vintageapplemac.com/files/games/Galactica%201.1.2.sit
    - https://github.com/benletchford/systemless/issues/7293
    license: Galactica 1.1.2 shareware distribution notice
    rights_holder: Ed Zavada
    permission: >-
      The in-game Shareware Registration notice and bundled English documentation
      explicitly permit free redistribution of the complete, unmodified unregistered
      package while retaining the $10 Kagi shareware registration terms.
    notes: >-
      Complete original Galactica 1.1.2 StuffIt archive (1,093,837 bytes, SHA-256
      06db3e41350751cf17cd3ea21d27e941213f49354755b2c67f2510de8fa0f03f), served without
      alteration. Retains the fat application, all language modules, documentation,
      music, tutorial and Register application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b3fa00eae26f896e912a53499344e870984ca69a657c2eb7bfc1291c58142baf
    size_bytes: 13772
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7293
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 800-by-600 deterministic native PPC 8-bit guest framebuffer to the
      800-by-580 Sector View and System Information content surface on Turn 1,
      excluding the Classic Mac menu bar without altering game pixels.
- id: archive-68k
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/galactica-112.hqx
    expected_sha256: de5260fced2d9d8ff500ec712b7e88cb37385d6f6487aba7641d59054a37ede3
    expected_size: 1618509
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/galactica-112.hqx
    - https://github.com/benletchford/systemless/issues/8891
    license: Shareware (freely redistributable unmodified)
    rights_holder: Edmund Zavada
    permission: 'Submitted by Edmund Zavada (ezavada@io.com) to the Info-Mac archive. The in-app
      registration dialog expressly states: "Galactica is shareware. This means that you may freely
      distribute the unmodified package, but if you decide to keep it, please pay $10 for it."'
    notes: Original BinHex archive galactica-112.hqx (1,618,509 bytes, SHA-256 de5260fced2d9d8ff500ec712b7e88cb37385d6f6487aba7641d59054a37ede3),
      containing the Galactica 1.1.2 application.
- id: capture-galactica-112
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/galactica/galactica-112.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8891
    license: Shareware (freely redistributable unmodified)
    rights_holder: Edmund Zavada
    permission: Captured from the unchanged galactica-112.hqx archive running in Systemless.
references:
- https://www.vintageapplemac.com/software/games/g/
- https://github.com/benletchford/systemless/issues/7293
architecture_archives:
  ppc: archive
  68k: archive-68k
architecture_runtime:
  68k: {}
---

![Galactica gameplay](https://assets.systemless.org/catalogue/media/sha256/b3/b3fa00eae26f896e912a53499344e870984ca69a657c2eb7bfc1291c58142baf.png)

Explore star systems, manage planetary growth, research new technology and build
starships in **Galactica**, **Ed Zavada's** classic turn-based Macintosh 4X
space strategy game.

Dismiss the startup **Shareware Registration** notice with **Not Yet**, close
the **Welcome** and credits windows, then click **Begin Game** in **Game Setup**
to create a new galaxy and start **Turn 1** from your home system.

This entry uses the complete, unregistered **Galactica 1.1.2** shareware
package, including all language modules, documentation, music and the original
Register application. Bounded native PowerPC testing covers startup, galaxy
creation, login, Turn 1 display and Turn 2 starship construction. Browser gameplay
has not been verified.

Choose 68K or PowerPC before launching to use the original archive for that processor.
