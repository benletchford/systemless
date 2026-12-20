---
id: burning-monkey-solitaire
kind: game
title: Burning Monkey Solitaire 1.0
summary: >-
  Classic 1998 Macintosh shareware Klondike solitaire by Freeverse Software set
  in a raucous monkey-filled theater, complete with animated ape spectators,
  custom simian face cards, and playful commentary.
developer: Freeverse Software
publisher: Freeverse Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 00f2a2e99
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      burning-monkey-solitair-sm.hqx archive on Classic 68K
      (Monkey Solitaire (small) ƒ/Burning Monkey Solitaire). Verifies advancing
      past the animated title screen, dismissing the Freeverse shareware
      registration dialog (Don't Register), rendering the full monkey-theater
      Klondike tableau, clicking the stock deck to deal cards to the waste
      pile, and dragging the 6 of spades onto the 7 of diamonds across 630
      frontend ticks (1,230 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8498
runtime:
  executable_path: Monkey Solitaire (small) ƒ/Burning Monkey Solitaire
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/burning-monkey-solitair-sm.hqx
    expected_sha256: 0dd56a4163a6a32134caeb7cd80c2882b9ceae2816c79bdc5c53b75c98c8386e
    expected_size: 2120199
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/burning-monkey-solitair-sm.hqx
    - https://github.com/benletchford/systemless/issues/8498
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Explicitly labeled shareware in the in-app Freeverse registration dialog
      ($14.95 U.S. registration for the full version) and submitted directly to
      the Info-Mac archive by Freeverse Software (ian@freeverse.com).
    notes: >-
      Original BinHex archive burning-monkey-solitair-sm.hqx (2,120,199 bytes,
      SHA-256 0dd56a4163a6a32134caeb7cd80c2882b9ceae2816c79bdc5c53b75c98c8386e)
      containing Burning Monkey Solitaire 1.0 (small edition).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/burning-monkey-solitaire/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8498
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Captured from the unchanged burning-monkey-solitair-sm.hqx archive
      running in Systemless.
---

![Burning Monkey Solitaire 1.0 gameplay](incoming/burning-monkey-solitaire/gameplay.png)

**Burning Monkey Solitaire 1.0** is a beloved 1998 classic Macintosh shareware
solitaire game by Freeverse Software. Played inside a crowded theater of
animated apes and balcony hecklers, it pairs standard Klondike solitaire with
custom monkey-themed face cards, lively sound effects, and Freeverse's signature
humor.
