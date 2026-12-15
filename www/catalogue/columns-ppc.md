---
id: columns-ppc
kind: game
title: Columns PowerPC
summary: >-
  PowerPC-native classic Macintosh falling-gem puzzle game by Ron Packard and
  Greg Whitehead where players align matching jewels in rows, columns, or diagonals.
developer: Ron Packard & Greg Whitehead
publisher: Ron Packard & Greg Whitehead
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 5c03c3d1e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns PowerPC BinHex archive
      on PowerPC at 800x600. Boots cleanly to the title and High Scores window, starts
      a new game via File -> New Game, responds to J/K/L keyboard controls to move and
      cycle falling gem columns, lands columns in the well, and spawns subsequent
      columns across 356 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7794
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3
    size_bytes: 256283
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7794
    license: Shareware
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Author-submitted Info-Mac shareware distribution by Ron Packard and Greg
      Whitehead (blaster@best.com, May 1995).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC-native Columns
      application (256,283 bytes, SHA-256
      0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e11eeba61e7ff18a44c3d77b30c9e34756de22d6c5e4a481fdabff854e290362
    size_bytes: 54455
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7794
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Fresh Systemless capture from the freely redistributable Columns PowerPC
      Macintosh shareware distribution.
    notes: >-
      454-by-420 content-only PowerPC gameplay capture showing the dragon and
      treasure hoard background, falling and landed jewel columns, live score display, and no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
- https://github.com/benletchford/systemless/issues/7794
---

Columns PowerPC is a PowerPC-native shareware falling-gem puzzle game for
classic Macintosh by Ron Packard and Greg Whitehead. Arrange descending triplets
of colored jewels—shifting them left and right and cycling their vertical order
with the keyboard—to match three or more identical gems horizontally,
vertically, or diagonally before the well fills up.

![Columns PowerPC gameplay](https://assets.systemless.org/catalogue/media/sha256/e1/e11eeba61e7ff18a44c3d77b30c9e34756de22d6c5e4a481fdabff854e290362.png)
