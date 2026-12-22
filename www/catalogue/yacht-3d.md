---
id: yacht-3d
kind: game
title: Yacht-3D 1.1
summary: >-
  Classic 1997 PowerPC Macintosh 3D physics-simulated Yahtzee-style dice game
  by Roger Eastman (R-Squared Software) featuring tumbling 3D dice with
  shadows, solitaire and two-player scoring, and a timed blaster mode.
developer: Roger Eastman
publisher: R-Squared Software
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 58c43281e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Yacht-3D 1.1 (PPC) BinHex
      archive (Yacht-3D 1.1 (PPC)) on PowerPC. Dismisses the startup splash
      screen, shareware notice, and performance tip dialog, rolls the five
      physics-simulated 3D dice, waits for them to settle (4, 3, 3, 1, 6), and
      scores 17 in Chance (updating Lower Section and Total Score to 17 and
      resetting the dice for the next turn) across 1,350 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8706
runtime:
  executable_path: Yacht-3D 1.1 (PPC)
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/yacht-3d-11-ppc.hqx
    expected_sha256: 78426a2d30b09aca07128deaeac2814882a67a8b09f97e9c955148a14629ccf6
    expected_size: 604561
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/yacht-3d-11-ppc.hqx
    - https://github.com/benletchford/systemless/issues/8706
    license: Shareware
    rights_holder: Roger Eastman
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by the
      author Roger Eastman (R-Squared Software) to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Yacht-3D 1.1 (PPC) (604,561 bytes,
      SHA-256
      78426a2d30b09aca07128deaeac2814882a67a8b09f97e9c955148a14629ccf6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/yacht-3d/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8706
    rights_holder: Roger Eastman
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Yacht-3D 1.1 classic Macintosh application.
    notes: >-
      Content-only 525x375 gameplay capture of Yacht-3D 1.1 on PowerPC showing
      five 3D physics-simulated dice with shadows above the 4x4 grid and a
      scored 17 in Chance on the solitaire scorecard, with no Classic Mac menu
      bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/yacht-3d-11-ppc.hqx
- https://github.com/benletchford/systemless/issues/8706
---

![Yacht-3D 1.1 gameplay](incoming/yacht-3d/screenshot.png)

Roll five physics-simulated 3D dice in **Yacht-3D 1.1** (1997), **Roger
Eastman**'s classic PowerPC Macintosh Yahtzee-style dice game from **R-Squared
Software**. Watch the dice tumble and bounce across the 4x4 board, hold dice
between rolls, and fill out your solitaire or two-player scorecard—or switch to
**Blaster Mode** for a timed arcade twist.

## Getting Started

- Click the startup splash screen, wait briefly and click **OK** on the
  shareware notice, and dismiss the startup tip dialog to open the game board.
- Click **Roll** to toss the five 3D dice, click individual dice to keep them
  between rolls, and click a category on the scorecard to record your points.
- Use the **File** and **Options** menus to start a new game, switch player
  modes, or try Blaster Mode.
