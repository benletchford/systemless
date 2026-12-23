---
id: devildarts-20
kind: game
title: DevilDarts 2.0
summary: >-
  1997 classic Macintosh 68K and PowerPC dart game by Jason Kravitz
  featuring seven dart game modes, up to four human or computer players,
  and six fiendish opponents.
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
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    expected_sha256: 4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91
    expected_size: 894624
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/devil-darts-2-fat.hqx
    - https://github.com/benletchford/systemless/issues/8842
    license: Shareware (freely redistributable)
    rights_holder: Jason Kravitz
    permission: >-
      Submitted directly by the author Jason Kravitz
      (jkravitz@mindspring.com) to the Info-Mac archive as freely
      redistributable shareware.
    notes: >-
      Original BinHex archive devil-darts-2-fat.hqx (894,624 bytes,
      SHA-256
      4f67e4ede5de8f6ecaded3bbe3150d866a389b7f32a5a8782a29697421e27f91).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/devildarts-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8842
    license: Shareware (freely redistributable)
    rights_holder: Jason Kravitz
    permission: >-
      Captured from the unchanged devil-darts-2-fat.hqx archive
      running in Systemless.
---

![DevilDarts 2.0 gameplay](incoming/devildarts-20/screenshot.png)

**DevilDarts 2.0** is a 1997 classic Macintosh fat-binary (68K and PowerPC)
dart game by Jason Kravitz. Battle six fiendish opponents across seven dart
game modes—including Cricket, Clock, All Fives, 901, 701, 501, and 301—with
support for up to four human or computer players.
