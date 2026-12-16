---
id: wheel-of-fortune
kind: game
title: Wheel of Fortune
summary: >-
  Classic 68K Macintosh word-puzzle game where players spin the wheel, guess
  consonants, buy vowels, and solve hidden phrases across multiple puzzle categories.
developer: Info-Mac contributor (submitted by Stuart Watson)
publisher: Info-Mac Archive
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 154f61352
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Wheel of Fortune BinHex archive
      on 68K. Enters a player name, dismisses the extra-player prompt, spins the wheel
      four times, guesses consonants (R, S, N, L), reveals matching letter tiles (L
      and S) on the puzzle board, and enables Buy a Vowel across 942 frontend ticks
      (1,526 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8018
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 89a307335f4ea028de1b01dff308a24b510289f71c2f5d38680fdf82ddaac01d
    size_bytes: 15281
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/wheel-of-fortune.hqx
    - https://github.com/benletchford/systemless/issues/8018
    license: Freeware
    rights_holder: Original author (submitted to Info-Mac by Stuart Watson)
    permission: Freely redistributable Info-Mac freeware archive for Wheel of Fortune.
    notes: >-
      Original BinHex-encoded 68K Macintosh application for Wheel of Fortune (15,281
      bytes, SHA-256 89a307335f4ea028de1b01dff308a24b510289f71c2f5d38680fdf82ddaac01d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: fd88709c5b48db09615519db2e27d60e279e0ebcc814112744040fd2819c2f16
    size_bytes: 1770
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8018
    rights_holder: Original author (submitted to Info-Mac by Stuart Watson)
    permission: >-
      Fresh Systemless capture from the freely redistributable Wheel of Fortune
      distribution.
    notes: >-
      511-by-321 content-only 68K gameplay capture showing the puzzle board with
      revealed L and S tiles, the spinning wheel at 250, unused letter tracker, and enabled
      Buy a Vowel control.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/wheel-of-fortune.hqx
- https://github.com/benletchford/systemless/issues/8018
---

Wheel of Fortune is a classic 68K Macintosh word-puzzle game inspired by the
television game show, featuring multi-player turns, selectable puzzle
categories, a spinning prize wheel, consonant guessing, vowel buying, and
phrase solving.

![Wheel of Fortune gameplay](https://assets.systemless.org/catalogue/media/sha256/fd/fd88709c5b48db09615519db2e27d60e279e0ebcc814112744040fd2819c2f16.png)

Enter one or more player names at startup and click **No More** to begin. Click
**Spin**, pick a consonant from the **Unused Letters** row to reveal matching
tiles, and use **Buy a Vowel** or **Solve** once you have built up your score.
