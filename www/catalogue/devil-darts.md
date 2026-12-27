---
id: devil-darts
kind: game
title: DevilDarts 2.0
summary: >-
  Classic Macintosh fat-binary shareware darts game by Jason Kravitz where you
  battle six fiendish computer opponents across seven dart game variations including
  Cricket.
developer: Jason Kravitz
publisher: Jason Kravitz
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
aliases:
- /devildarts-20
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
      BinHex/StuffIt archive (DevilDarts 2.0 FAT) on PowerPC. Starts a new Cricket game via File ->
      New Game, picks up and throws all three darts with animating horizontal accuracy
      and vertical power meters, records flaming slashes on 19 and 18 (Single 19) for
      Jimmy, and switches via the P button to computer opponent Morty (Triple 1) across
      660 frontend ticks (629 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7446
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 95f78536f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged DevilDarts 2.0 FAT
      BinHex/StuffIt archive (DevilDarts 2.0 FAT) on Classic 68K. Completes the same
      660-frontend-tick (1,227-guest-tick) Cricket round with identical dartboard, scoreboard, and
      opponent turn transitions and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7446
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 0e74b0aa7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged
      devil-darts-2-fat.hqx archive on PowerPC (DevilDarts 2.0 FAT).
      Verifies booting to the main DevilDarts screen, starting a new
      Cricket game via File -> New Game to open the scoreboard doors,
      passing the turn to Player 2 (Morty), and animating dart throws
      onto the board (Triple 1, Double Bull) with Cricket scoreboard
      updates, with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8842
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 0e74b0aa7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      devil-darts-2-fat.hqx archive on 68K (DevilDarts 2.0 FAT).
      Verifies booting to the main DevilDarts screen, starting a new
      Cricket game via File -> New Game, passing the turn to Player 2
      (Morty), and animating dart throws onto the board, with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8842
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
    type: sha256
    sha256: 4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91
    size_bytes: 894624
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    - https://github.com/benletchford/systemless/issues/7446
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    - https://github.com/benletchford/systemless/issues/8842
    license: Shareware
    rights_holder: Jason Kravitz
    permission: 'Author-submitted shareware in the original Info-Mac distribution (devil-darts-2-fat.hqx,
      From: jkravitz@mindspring.com), with an explicit redistribution grant in the bundled DevilDarts
      Manual: "Feel free to distribute DevilDarts. Make sure you include the game file, the register
      file, the MUSIC folder and this manual. If you would like to include DevilDarts on a CD
      collection, please contact me first."'
    notes: Original BinHex-encoded StuffIt archive containing DevilDarts 2.0 FAT, Register, MUSIC/DEEP.S3M,
      and DevilDarts Manual (894,624 bytes, SHA-256 4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: f021a45231c2535e7c4f6d40844fbf6731c330fb2ba8550202ba14cfe2e5fdf2
    size_bytes: 104884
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
      668-by-488 content-only PowerPC gameplay capture showing the fiery DevilDarts
      title, Cricket scoreboard with flaming slashes on 19 and 18 for Player 1, Jimmy's
      status panel (Single 19, Round 1), and the dartboard with three thrown darts,
      excluding the Classic Mac menu bar and host UI.
- id: capture-devildarts-20
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/devil-darts/devildarts-20.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8842
    license: Shareware (freely redistributable)
    rights_holder: Jason Kravitz
    permission: Captured from the unchanged devil-darts-2-fat.hqx archive running in Systemless.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
- https://github.com/benletchford/systemless/issues/7446
---

![DevilDarts 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/f0/f021a45231c2535e7c4f6d40844fbf6731c330fb2ba8550202ba14cfe2e5fdf2.png)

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
