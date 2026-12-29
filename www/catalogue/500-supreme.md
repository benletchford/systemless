---
id: 500-supreme
kind: game
title: 500 Supreme 1.0
summary: >-
  Classic Macintosh trick-taking card game of Five Hundred by John McLaughlin
  featuring four-player bidding, Misère contracts, and three computer opponents.
developer: John McLaughlin
publisher: John McLaughlin
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
aliases:
- /500-supreme-1-0
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 3172caf13
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 500 Supreme 1.0 BinHex archive
      on Classic 68K. Dismisses the shareware dialog via Not Yet after its countdown,
      opens Game -> New Game to deal a 10-card hand, passes the bid so opponents win an
      8 Hearts contract, and plays 8 of Clubs to follow suit in trick 1 across 1,053
      frontend ticks (1,620 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8008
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
    type: sha256
    sha256: 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997
    size_bytes: 320189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    - https://github.com/benletchford/systemless/issues/8008
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    - https://github.com/benletchford/systemless/issues/9096
    license: Shareware
    rights_holder: John McLaughlin
    permission: Freely redistributable Info-Mac shareware archive submitted directly by author
      John McLaughlin (m9305474@student.anu.edu.au).
    notes: Original BinHex-encoded Compact Pro archive for 500 Supreme 1.0 (320,189 bytes, SHA-256
      4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 3ed651c1952c769575fbc580fa782fdd9853f1f9ebf2048eb0b5aafc89c52c69
    size_bytes: 7134
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8008
    rights_holder: John McLaughlin
    permission: >-
      Fresh Systemless capture from the freely redistributable 500 Supreme 1.0
      distribution.
    notes: >-
      512-by-320 content-only Classic 68K gameplay capture showing the green felt
      table, trick 1 cards (Ace, 7, 6, and 8 of Clubs), 8 Hearts contract indicator,
      Us/Them score boxes, trick counter, and the player's remaining 9-card hand.
- id: capture-500-supreme-1-0
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/500-supreme/500-supreme-1-0.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9096
    license: Shareware (John McLaughlin / Info-Mac)
    rights_holder: John McLaughlin
    permission: Captured from the unchanged five-hundred-supreme.hqx archive running in Systemless
      on Classic 68K.
    notes: Content-only 512x320 gameplay screenshot of 500 Supreme 1.0 showing the green-felt
      card table, four-card trick in Spades, 7 Diamonds contract indicator, team scores, trick
      counter, and player hand.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
- https://github.com/benletchford/systemless/issues/8008
---

500 Supreme 1.0 is a 1995 classic Macintosh version of the trick-taking card game
Five Hundred by John McLaughlin, pairing you with a computer partner against two
computer opponents.

Wait for the startup dialog countdown and click **Not Yet**, then choose
**Game → New Game** to deal a hand, place your bid (or pass), and click cards in
your hand to play each trick.
