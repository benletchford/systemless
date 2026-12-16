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
      opens Game -> New Game to deal a 10-card hand, passes the bid so opponents win
      an 8 Hearts contract, and plays 8 of Clubs to follow suit in trick 1 across
      1,053 frontend ticks (1,620 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8008
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    expected_sha256: 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997
    expected_size: 320189
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/five-hundred-supreme.hqx
    - https://github.com/benletchford/systemless/issues/8008
    license: Shareware
    rights_holder: John McLaughlin
    permission: >-
      Freely redistributable Info-Mac shareware archive submitted directly by author
      John McLaughlin (m9305474@student.anu.edu.au).
    notes: >-
      Original BinHex-encoded Compact Pro archive for 500 Supreme 1.0 (320,189 bytes,
      SHA-256 4b7e6234647633e6df057c650c79d1ecb171bf86113083e477f3210c2a918997).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/500-supreme/gameplay-screenshot.png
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
