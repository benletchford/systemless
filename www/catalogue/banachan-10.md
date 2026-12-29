---
id: banachan-10
kind: game
title: Banachan 1.0
summary: >-
  Classic PowerPC Macintosh tiling puzzle game by Junzo Sato (RoboDog) where you
  shift and swap stone tiles to form a circle of four teal quarters and a line
  of three yellow discs at the same time.
developer: Junzo Sato
publisher: RoboDog
year: 2000
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 2f6d85331
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Banachan 1.0 BinHex
      archive on PowerPC (--prefer-powerpc). Dismisses the About dialog via OK
      and executes left-shift, vertical-swap, and right-shift tile moves across
      304 frontend ticks (304 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8803
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/banachan-10.hqx
    expected_sha256: a2e4a31c7a9750d43ab444624069b7aa8d21f5ead6986ddff60fc806be6a3d04
    expected_size: 1837822
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/banachan-10.hqx
    - https://github.com/benletchford/systemless/issues/8803
    license: Shareware
    rights_holder: Junzo Sato
    permission: >-
      Freely redistributable shareware submitted directly by author Junzo Sato
      (RoboDog <robodog@geocities.co.jp>) to the Info-Mac archives
      (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Banachan 1.0 for PowerPC Macintosh
      (1,837,822 bytes, SHA-256
      a2e4a31c7a9750d43ab444624069b7aa8d21f5ead6986ddff60fc806be6a3d04).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/banachan-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8803
    rights_holder: Junzo Sato
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      release of Banachan 1.0 classic Macintosh application.
    notes: >-
      Content-only 601x353 gameplay capture of Banachan 1.0 on PowerPC showing
      the stone tile grid mid-puzzle after shifting and swapping tiles, with no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/banachan-10.hqx
- https://github.com/benletchford/systemless/issues/8803
---

![Banachan 1.0 gameplay](incoming/banachan-10/screenshot.png)

Rearrange the stone tiles in **Banachan 1.0**, a 2000 PowerPC Macintosh tiling
puzzle by **Junzo Sato** (**RoboDog**).

## Getting Started

- Click **OK** on the startup **About** dialog to reveal the puzzle board.
- Use the left-shift, vertical-swap, and right-shift command buttons in the
  lower-right corner to move tiles until the four teal quarter-circle pieces
  form a complete circle and the three yellow discs align in a row at the same
  time.
