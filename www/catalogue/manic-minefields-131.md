---
id: manic-minefields-131
kind: game
title: Manic Minefields 1.3.1
summary: >-
  Classic PowerPC Macintosh Minesweeper-style puzzle game by Addiction Interactive HB
  featuring themed minefields, custom board sizes, and digital mine and timer displays.
developer: Addiction Interactive HB
publisher: Addiction Interactive HB
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 4b3bf5879
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Manic Minefields 1.3.1 BinHex
      archive on PowerPC. Dismisses the startup splash and unregistered shareware
      banner, opens the Army minefield board in 16-bit color, and clicks grid tiles
      to reveal numbered squares, flag a mine, and advance the timer and counters
      across 876 frontend ticks (876 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8010
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/manic-minefields-131.hqx
    expected_sha256: 150fdbb33c581647392410d10e4ed44643e604da4934a54f15636bfb12d904a3
    expected_size: 836407
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/manic-minefields-131.hqx
    - https://github.com/benletchford/systemless/issues/8010
    license: Shareware
    rights_holder: Addiction Interactive HB
    permission: >-
      Freely redistributable Info-Mac shareware archive for Manic Minefields 1.3.1.
    notes: >-
      Original BinHex-encoded StuffIt archive for Manic Minefields 1.3.1 (836,407 bytes,
      SHA-256 150fdbb33c581647392410d10e4ed44643e604da4934a54f15636bfb12d904a3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/manic-minefields-131/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8010
    rights_holder: Addiction Interactive HB
    permission: >-
      Fresh Systemless capture from the freely redistributable Manic Minefields 1.3.1
      distribution.
    notes: >-
      161-by-240 content-only PowerPC gameplay capture showing the Army minefield
      board, flag and mine counters, elapsed timer, revealed numbered tiles, and a
      flagged square.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/manic-minefields-131.hqx
- https://github.com/benletchford/systemless/issues/8010
---

Manic Minefields 1.3.1 is a 1999 PowerPC Macintosh Minesweeper-style puzzle game
developed by Addiction Interactive HB, featuring themed boards, configurable
minefield sizes, and digital mine and timer readouts.

Click past the startup splash screen and press **Return** to dismiss the
unregistered shareware banner, then click inside the **Army** minefield window to
reveal tiles and flag suspected mines.
