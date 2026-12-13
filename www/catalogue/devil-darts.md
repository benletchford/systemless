---
id: devil-darts
kind: game
title: DevilDarts 2.0
summary: >-
  Classic Macintosh fat-binary shareware darts game by Jason Kravitz where you
  battle six fiendish computer opponents across seven dart game variations
  including Cricket.
developer: Jason Kravitz
publisher: Jason Kravitz
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 95f78536f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged DevilDarts 2.0 FAT
      BinHex/StuffIt archive (DevilDarts 2.0 FAT) on PowerPC. Starts a new
      Cricket game via File -> New Game, picks up and throws all three darts
      with animating horizontal accuracy and vertical power meters, records
      flaming slashes on 19 and 18 (Single 19) for Jimmy, and switches via the
      P button to computer opponent Morty (Triple 1) across 660 frontend ticks
      (629 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7446
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 95f78536f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged DevilDarts 2.0 FAT
      BinHex/StuffIt archive (DevilDarts 2.0 FAT) on Classic 68K. Completes the
      same 660-frontend-tick (1,227-guest-tick) Cricket round with identical
      dartboard, scoreboard, and opponent turn transitions and zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7446
runtime:
  executable_path: DevilDarts 2.0 FAT
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    expected_sha256: 4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91
    expected_size: 894624
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    - https://github.com/benletchford/systemless/issues/7446
    license: Shareware
    rights_holder: Jason Kravitz
    permission: >-
      Author-submitted shareware in the original Info-Mac distribution
      (devil-darts-2-fat.hqx, From: jkravitz@mindspring.com), with an explicit
      redistribution grant in the bundled DevilDarts Manual: "Feel free to
      distribute DevilDarts. Make sure you include the game file, the register
      file, the MUSIC folder and this manual. If you would like to include
      DevilDarts on a CD collection, please contact me first."
    notes: >-
      Original BinHex-encoded StuffIt archive containing DevilDarts 2.0 FAT,
      Register, MUSIC/DEEP.S3M, and DevilDarts Manual (894,624 bytes, SHA-256
      4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/devil-darts/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7446
    rights_holder: Jason Kravitz
    permission: >-
      Fresh Systemless capture from the freely redistributable DevilDarts 2.0
      Macintosh shareware application.
    notes: >-
      668-by-488 content-only PowerPC gameplay capture showing the fiery
      DevilDarts title, Cricket scoreboard with flaming slashes on 19 and 18
      for Player 1, Jimmy's status panel (Single 19, Round 1), and the
      dartboard with three thrown darts, excluding the Classic Mac menu bar and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
- https://github.com/benletchford/systemless/issues/7446
---

![DevilDarts 2.0 gameplay](incoming/devil-darts/gameplay.png)

Play **DevilDarts 2.0** (1997), **Jason Kravitz's** classic Macintosh
fat-binary shareware darts game with character artwork by **Brian Brasher**.
Challenge up to four human or computer opponents across seven dart game
variations, including Cricket, against six fiendish dart players from
damnation.

## Controls

- **File -> New Game (`Cmd+N`)** — Start a new game of the selected dart variant
- **Click a dart below the board** — Pick up a dart to throw (three darts per turn)
- **Move mouse over board & click** — Aim the dart tip and click to throw using the horizontal accuracy bar and vertical power meter
- **Click the `P` button** — Advance to the next player's turn after throwing all three darts
