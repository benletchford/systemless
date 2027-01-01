---
id: trojka
kind: game
title: "Trojka 1.0"
summary: >-
  Classic 1994 Macintosh falling-block puzzle game by Maarten Los (E4-Software)
  where players arrange falling coloured blocks into horizontal or diagonal
  trios for chain-reaction scores.
developer: Maarten Los
publisher: E4-Software
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: c34f644ed
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged trojka-1.0.cpt archive on
      Classic 68K. Verified the high-score table, About Trojka shareware dialog,
      File -> New game, left/right arrow movement, Space bar hard drops, block
      stacking, and live Score, Speed, and Statistics updates across 578
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9705
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/trojka-1.0.cpt
    expected_sha256: c8081df7e86e95ba65f88e01d70fbac89e2c5ac19f2ffb00506264a90d9373a6
    expected_size: 323456
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/trojka-1.0.cpt
    - https://github.com/benletchford/systemless/issues/9705
    license: Shareware
    rights_holder: Maarten Los (E4-Software)
    permission: >-
      Shareware distribution as stated in the in-app About Trojka dialog:
      "This game is shareware. If you keep playing this game, you MUST send a
      registration fee of US$10 or 15 Dutch guilders by Eurocheque to:
      E4-Software, attn: M. Los, P.O. Box 616, 5600 AP Eindhoven, The
      Netherlands".
    notes: >-
      Original Compact Pro archive trojka-1.0.cpt (323,456 bytes, SHA-256
      c8081df7e86e95ba65f88e01d70fbac89e2c5ac19f2ffb00506264a90d9373a6)
      containing the Classic 68K Macintosh application Trojka 1.0
      (Copyright © 1989-1994 by Maarten Los, licensed to E4-Software).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/trojka/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9705
    license: Shareware
    rights_holder: Maarten Los (E4-Software)
    permission: >-
      Captured from the unchanged trojka-1.0.cpt archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 513x322 screenshot of Trojka 1.0 running on Classic 68K
      during active gameplay, showing stacked and falling coloured blocks in the
      well alongside live Score (74), Speed (5), and Statistics counters.
---

![Trojka 1.0 gameplay screenshot showing falling coloured blocks in the well with Score, Speed, and Statistics panels](incoming/trojka/screenshot.png)

*Trojka 1.0* is a classic 1994 Macintosh falling-block puzzle game by **Maarten
Los** (**E4-Software**).

Choose **File → New game** (`⌘N`) to start, steer falling coloured blocks with
the left and right arrow keys, and press the Space bar to drop them into the
five-column well. Align three or more matching blocks horizontally or diagonally
to clear them and trigger chain-reaction bonuses.
