---
id: goldpusher
kind: game
title: "GoldPusher"
summary: >-
  Freeware classic Macintosh puzzle, strategy, and action game by Willem Vree
  featuring 207 rooms where you guide a leprechaun to push pots of gold past
  boulders, creatures, and traps.
developer: Willem Vree
publisher: Willem Vree
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "gold-pusher-14/GoldPusher"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 86222ac6d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gold-pusher-14.hqx
      archive on Classic 68K. Boots cleanly into 256-color DEMO MODE, starts
      Room 1 ("1: Look around (bonus: 10)") on click, responds to arrow-key
      movement with live boulder/creature animation and score progression
      (0 to 9), and displays the About credits screen across 249 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9662
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/gold-pusher-14.hqx
    expected_sha256: 9824a42a3de896da2bdaf34a8923212562b91500ac7ab1761086c1c68b8b68c2
    expected_size: 816230
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/gold-pusher-14.hqx
    - https://github.com/benletchford/systemless/issues/9662
    license: Freeware (Info-Mac)
    rights_holder: Willem Vree
    permission: >-
      Explicitly distributed as freeware on Info-Mac by author Willem Vree
      (wimv@fwi.uva.nl): "GoldPusher is a game with a mixture of puzzles,
      strategy and action. The game is freeware. However, to enable the 'Show
      Solution' feature you have to obtain a registration code."
    notes: >-
      Original BinHex-encoded archive gold-pusher-14.hqx (816,230 bytes,
      SHA-256 9824a42a3de896da2bdaf34a8923212562b91500ac7ab1761086c1c68b8b68c2)
      containing the 68K Macintosh application GoldPusher 1.4 and Gold Edit.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/goldpusher/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9662
    license: Freeware (Info-Mac)
    rights_holder: Willem Vree
    permission: >-
      Captured from the unchanged gold-pusher-14.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 512x342 screenshot of GoldPusher 1.4 running on 68K in
      Room 1 ("1: Look around"), showing the leprechaun, pot of gold, rolling
      boulders, creatures, and score counter.
---

![GoldPusher gameplay screenshot showing Room 1 with the leprechaun, pot of gold, boulders, and creatures](incoming/goldpusher/screenshot.png)

*GoldPusher* is a classic Macintosh freeware puzzle, strategy, and action game
programmed by **Willem Vree** with artwork and puzzles by **Daniël Vree** and
**Erich Friedman**.

Press any key or click the window to leave demo mode and enter the 207 puzzle
and arcade rooms. Use the arrow keys to guide the leprechaun, push pots of gold
to the rainbow, and avoid rolling boulders and wandering creatures.
