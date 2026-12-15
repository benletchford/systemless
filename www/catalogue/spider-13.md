---
id: spider-13
kind: game
title: Spider 1.3
summary: >-
  Classic Macintosh 68K two-deck Spider solitaire game by Steven R. Weiss
  featuring color card graphics, sound effects, built-in rules, and ten-column tableau
  play.
developer: Steven R. Weiss
publisher: Steven R. Weiss
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: e15f68795
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Spider 1.3 BinHex Compact Pro
      archive on Classic 68K at 800x600. Boots cleanly to the Welcome to Spider dialog,
      dismisses via Done, deals the ten-column two-deck tableau, drags 7H onto 8D
      (flipping KH in column 10), and deals a fresh row of ten cards from the bottom-left
      stock pile over 480 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7830
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 7c28b73d790a7b27e228a018a21ce4bdf3903ef211e53690fdbdf59574a55735
    size_bytes: 243265
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/spider-13.hqx
    - https://github.com/benletchford/systemless/issues/7830
    license: Demo
    rights_holder: Steven R. Weiss
    permission: >-
      Author-submitted Info-Mac distribution by Steven R. Weiss (srw@garnet.msen.com
      / srw@cyberspace.org) on 6 Nov 1994 for public download from the Info-Mac
      archives.
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Spider demo 1.3 (243,265
      bytes, SHA-256 7c28b73d790a7b27e228a018a21ce4bdf3903ef211e53690fdbdf59574a55735).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: fa7dd8296d8233f7634cd580de9ba5eb2c7bc5b0347071cd235b60355cdae29c
    size_bytes: 11912
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7830
    rights_holder: Steven R. Weiss
    permission: >-
      Fresh Systemless capture from the freely redistributable Spider 1.3 Macintosh
      Info-Mac demo distribution.
    notes: >-
      624-by-426 content-only Classic 68K gameplay capture showing the ten-column
      two-deck Spider tableau after moving 7H onto 8D and dealing a row of ten cards from
      the stock pile, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/spider-13.hqx
- https://github.com/benletchford/systemless/issues/7830
---

Spider 1.3 is a classic Macintosh 68K two-deck Spider solitaire game by Steven
R. Weiss. Build descending runs across ten tableau columns, deal fresh rows from
the stock pile, and consult the built-in rules and options on the green
spider-patterned felt table.

![Spider 1.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/fa/fa7dd8296d8233f7634cd580de9ba5eb2c7bc5b0347071cd235b60355cdae29c.png)
