---
id: tri-tac-toe-11
kind: game
title: "Tri-Tac-Toe 1.1"
summary: >-
  1997 classic 68K Macintosh 3D-perspective Tic-Tac-Toe game by Seth Tabberer
  (Sandy Knoll Software), combining a tilted wooden board with 3D-rendered X
  and O pieces and selectable piece styles.
developer: Seth Tabberer
publisher: Sandy Knoll Software
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 6502099c0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged tri-tac-toe-11.hqx BinHex
      archive on 68K. Verified startup into the Sandy Knoll Software splash
      screen, clicking to open the Tri-Tac-Toe 3D perspective board window,
      placing 3D X pieces by clicking board squares, and computer AI responses
      placing 3D O pieces across 324 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9829
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/%7ftri-tac-toe-11.hqx
    expected_sha256: 7d387f2eb928d5040d40185ca81ebf76be4439938f64024f59a62c97e38dfcbb
    expected_size: 185645
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/%7ftri-tac-toe-11.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/00brd-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9829
    license: Shareware
    rights_holder: Seth Tabberer
    permission: >-
      Freely redistributable Postcard-ware submitted directly by author Seth
      Tabberer to the public Info-Mac Macintosh games archive.
    notes: >-
      Original BinHex archive tri-tac-toe-11.hqx (185,645 bytes, SHA-256
      7d387f2eb928d5040d40185ca81ebf76be4439938f64024f59a62c97e38dfcbb)
      containing Tri-Tac-Toe V1.1 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/tri-tac-toe-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9829
    license: Shareware
    rights_holder: Seth Tabberer
    permission: >-
      Captured from the unchanged tri-tac-toe-11.hqx archive running in
      Systemless on 68K.
    notes: >-
      454-by-215 content-only screenshot of Tri-Tac-Toe 1.1 running on 68K,
      showing an active match on the 3D-perspective wooden board with rendered
      X and O pieces placed in play.
---

![Tri-Tac-Toe 1.1 gameplay screenshot showing 3D-rendered X and O pieces on the tilted wooden board](incoming/tri-tac-toe-11/screenshot.png)

*Tri-Tac-Toe 1.1* is a 1997 classic 68K Macintosh Tic-Tac-Toe game by Seth
Tabberer (Sandy Knoll Software). It pairs a perspective-tilted wooden board
with 3D-rendered X and O pieces and selectable piece styles from the Pieces
menu.
