---
id: 500-supreme-1-0
kind: game
title: "500 Supreme 1.0"
summary: >-
  Classic 68K Macintosh color card game implementing four-player Australian 500
  against three computer opponents with full bidding, Misère, and trick play.
developer: John McLaughlin
publisher: John McLaughlin
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "500 Supreme ƒ/500 Supreme 1.0"
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: f9e86efae
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-hundred-supreme.hqx
      archive on Classic 68K at 800x600 (500 Supreme ƒ/500 Supreme 1.0). Boots
      to the shareware dialog, waits for the Not Yet timer, loads all card
      graphics into the green-felt table window, starts a new game via
      Game -> New Game, passes while East wins a 7 Diamonds contract and leads
      the 5 of Spades, plays the Ace of Spades to complete trick 1 with West
      (8 of Spades) and North (6 of Spades), and awards trick 1 to Us across
      1,410 frontend ticks (1,972 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9096
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    expected_sha256: 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997
    expected_size: 320189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    - https://github.com/benletchford/systemless/issues/9096
    license: Shareware (John McLaughlin / Info-Mac)
    rights_holder: John McLaughlin
    permission: >-
      Author-submitted classic Macintosh shareware card game
      (From: m9305474@student.anu.edu.au (John McLaughlin)) distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive five-hundred-supreme.hqx (320,189 bytes,
      SHA-256 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997)
      containing the Classic 68K application 500 Supreme 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/500-supreme-1-0/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9096
    license: Shareware (John McLaughlin / Info-Mac)
    rights_holder: John McLaughlin
    permission: >-
      Captured from the unchanged five-hundred-supreme.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 512x320 gameplay screenshot of 500 Supreme 1.0 showing the
      green-felt card table, four-card trick in Spades, 7 Diamonds contract
      indicator, team scores, trick counter, and player hand.
---

**500 Supreme 1.0** is a classic 68K Macintosh shareware card game written by
**John McLaughlin** in 1995 and submitted to the Info-Mac Archive.

Players compete in four-player Australian 500 against three computer opponents
with color card graphics, full suit and No Trumps bidding, Misère bids, and
trick play.

![500 Supreme 1.0 gameplay](incoming/500-supreme-1-0/screenshot.png)
