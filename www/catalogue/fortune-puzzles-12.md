---
id: fortune-puzzles-12
kind: game
title: Fortune Puzzles 1.2
summary: >-
  Classic 68K Macintosh word-search puzzle game by Shari where solving themed
  word-search grids reveals fortunes from Madame Murghi.
developer: Shari
publisher: Gypsy's Mac Game Page
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: afba28050
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged fortune-puzzles-12.hqx
      archive on classic 68K. Boots cleanly to Madame Murghi's crystal ball,
      transitions to the EDIBLES word-search puzzle on click, and highlights
      and crosses out MAIZE on drag selection across 755 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8911
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/fortune-puzzles-12.hqx
    expected_sha256: 6a15a64798a8b8d900bcb6906728ab6caa119efd894a2b4e22c4ba7ba80844ae
    expected_size: 1153438
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/fortune-puzzles-12.hqx
    - https://github.com/benletchford/systemless/issues/8911
    license: Freeware (submitted to Info-Mac)
    rights_holder: Shari
    permission: >-
      Submitted by the author (shari@stsi.net) to the Info-Mac archive as
      Freeware.
    notes: >-
      Original BinHex archive fortune-puzzles-12.hqx (1,153,438 bytes, SHA-256
      6a15a64798a8b8d900bcb6906728ab6caa119efd894a2b4e22c4ba7ba80844ae),
      containing the 68K standalone Fortune Puzzles 1.2 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fortune-puzzles-12/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8911
    license: Freeware (submitted to Info-Mac)
    rights_holder: Shari
    permission: >-
      Captured from the unchanged fortune-puzzles-12.hqx archive running in
      Systemless.
---

![Fortune Puzzles 1.2 gameplay](incoming/fortune-puzzles-12/screenshot.png)

**Fortune Puzzles 1.2** is a classic 68K Macintosh word-search puzzle game by
Shari. Click Madame Murghi's crystal ball to open themed word-search grids and
drag across hidden words to cross them off and reveal your fortune.
