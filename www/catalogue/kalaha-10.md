---
id: kalaha-10
kind: game
title: Kalaha 1.0
summary: >-
  Classic 1997 Macintosh Fat Binary implementation of the ancient Mancala / Kalaha
  board game with a textured stone board, computer opponent, and configurable
  difficulty and ball counts.
developer: Joachim Kulla
publisher: Joachim Kulla
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1fea5112a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged kalaha-10.hqx archive on
      PowerPC (--prefer-powerpc) at 800x600. Opens the 556x341 Kalaha game board,
      starts a new game from Game -> New Game (populating all 12 pits with 6 balls
      each), sows Human pit 1 counter-clockwise across pits 2-6, and sows Human
      pit 3 across pits 4-6 into the Human Kalaha store (2 balls) and the
      Computer's top-right pits across 460 frontend ticks (424 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8190
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1fea5112a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged kalaha-10.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Opens the 556x341 Kalaha game
      board, starts a new game from Game -> New Game, and completes the same
      multi-turn sowing sequence across 460 frontend ticks (1,022 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8190
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/kalaha-10.hqx
    expected_sha256: 08f509ea58b2afad015358c5f8465c762a54a1d623456cfd428094c8a606fc2b
    expected_size: 380030
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/kalaha-10.hqx
    - https://github.com/benletchford/systemless/issues/8190
    license: Shareware
    rights_holder: Joachim Kulla
    permission: >-
      Author-submitted shareware uploaded by Joachim Kulla
      (kulla@pudas.rydnet.lysator.liu.se) to the Info-Mac Archive with explicit
      permission for public and CD-ROM archive redistribution.
    notes: >-
      Original BinHex-encoded archive kalaha-10.hqx (380,030 bytes, SHA-256
      08f509ea58b2afad015358c5f8465c762a54a1d623456cfd428094c8a606fc2b)
      containing the Kalaha v1.0 Fat Binary for PowerPC and Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/kalaha-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8190
    rights_holder: Joachim Kulla
    permission: >-
      Fresh Systemless capture from the freely redistributable Kalaha 1.0
      Info-Mac archive distribution.
    notes: >-
      556-by-341 content-only PowerPC gameplay capture showing Kalaha v1.0
      mid-game after two sowing turns with balls in the Human Kalaha store and
      updated pit counts.
---

**Kalaha 1.0** is a 1997 Classic Macintosh Fat Binary implementation of the
ancient Mancala / Kalaha board game by Joachim Kulla.

Start a game from the **Game** menu, then click any of your six bottom pits to
sow its balls counter-clockwise around the stone board. Land your last ball in
your Kalaha store on the right for an extra turn, and adjust difficulty or
starting ball counts from the **Level** and **Balls** menus.
