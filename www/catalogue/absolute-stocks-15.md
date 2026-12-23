---
id: absolute-stocks-15
kind: game
title: Absolute Stocks 1.5
summary: >-
  1998 classic Macintosh stock market simulation game by Randy Jarrell
  (Splinter Software) where you buy and sell shares, track price history, and
  try to turn $10,000 into a million.
developer: Randy Jarrell (Splinter Software)
publisher: Splinter Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 054821a49
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged absolute-stocks.hqx
      archive on 68K. Verifies splash screen, dismissing the shareware notice
      and disclaimers panel, selecting BEI (Big End Industries) and buying 100
      shares (Current Funds 10,000 -> 5,000; portfolio shows BEI 100 / Sell Out
      Value 5000), and advancing to Day 2 via Next Day with updated market
      prices and daily changes, with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8866
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/absolute-stocks.hqx
    expected_sha256: 5c9f37c246a974a0de90d3cba34ae57627ab74632a10db86e98f7177bfe5b664
    expected_size: 487211
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/absolute-stocks.hqx
    - https://github.com/benletchford/systemless/issues/8866
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Randy Jarrell (Splinter Software)
    permission: >-
      Submitted directly by the author (candr5@earthlink.net) to the Info-Mac
      archive for public shareware distribution on 1998-11-12.
    notes: >-
      Original BinHex archive absolute-stocks.hqx (487,211 bytes, SHA-256
      5c9f37c246a974a0de90d3cba34ae57627ab74632a10db86e98f7177bfe5b664).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/absolute-stocks-15/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8866
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Randy Jarrell (Splinter Software)
    permission: >-
      Captured from the unchanged absolute-stocks.hqx archive running in
      Systemless.
---

![Absolute Stocks 1.5 gameplay](incoming/absolute-stocks-15/screenshot.png)

**Absolute Stocks 1.5** is a 1998 classic Macintosh stock market simulation
game by Randy Jarrell (Splinter Software). Start with $10,000, buy and sell
shares across fictitious companies, inspect price history, and advance day by
day as you try to build a million-dollar portfolio.
