---
id: qrax
kind: game
title: Qrax 1.4
summary: >-
  Classic Macintosh Qix-style arcade game by James Shaw. Capture territory on
  the playfield while evading sweeping firestix and border-patrolling sparx
  across more than 30 increasingly challenging levels.
developer: James Shaw
publisher: James Shaw
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 4a61fbaa6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged qrax-14.hqx archive on
      PowerPC (--prefer-powerpc) at 800x600. Accepts the 256-color switch
      prompt, dismisses the shareware notice, starts a New Game, moves the
      player marker along the border, and draws into the playfield to claim
      territory (blue filled region, score 90, 1% claimed) with active firestix,
      sparx, and stopwatch powerup across 1,115 frontend ticks (1,115 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8353
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: 4a61fbaa6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged qrax-14.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Completes the same startup,
      menu, movement, and territory-claim sequence (score 90, 1% claimed) across
      1,115 frontend ticks (1,715 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8353
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/qrax-14.hqx
    expected_sha256: 1500368f37684c6645b9f5b1a9944cf2498bb3bbdcb23ae828b1b22c260ace95
    expected_size: 1895515
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/qrax-14.hqx
    - https://github.com/benletchford/systemless/issues/8353
    license: Shareware
    rights_holder: James Shaw
    permission: >-
      Author-submitted classic Macintosh shareware (US$15) distributed via the
      Info-Mac Archive by James Shaw (jhs@CS.Princeton.EDU).
    notes: >-
      Original BinHex-encoded archive qrax-14.hqx (1,895,515 bytes, SHA-256
      1500368f37684c6645b9f5b1a9944cf2498bb3bbdcb23ae828b1b22c260ace95)
      containing the fat 68K/PowerPC Qrax 1.4 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/qrax/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8353
    license: Shareware
    rights_holder: James Shaw
    permission: >-
      Fresh Systemless capture from the freely redistributable Qrax 1.4
      Info-Mac shareware distribution.
    notes: >-
      PowerPC 640x480 content-only gameplay capture of Qrax 1.4 on Level 1
      after claiming territory in the upper-left corner (score 90, 1% claimed)
      with sweeping firestix, border sparx, and a stopwatch powerup.
---

![Qrax 1.4 gameplay](incoming/qrax/gameplay.png)

**Qrax 1.4** is a classic Macintosh Qix-style arcade game by **James Shaw**.
Guide your marker around the playfield perimeter and venture into open space to
claim territory while avoiding the sweeping firestix and patrolling sparx across
more than 30 levels.

Click **Switch to 256** and **Not yet** on startup, click **New Game**, move
with the numeric keypad (**8/4/5/6** or **8/4/2/6**), and hold **Shift** or
**Z** to draw lines and claim territory.
