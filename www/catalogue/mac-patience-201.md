---
id: mac-patience-201
kind: game
title: MacPatience 2.01
summary: >-
  Classic Macintosh solitaire card game collection by Niklas Frykholm featuring
  five patience variants (Klondyke, Golf, Fan, Pyramide, and Hungarian Slammer)
  with color and monochrome graphics and sampled sound effects.
developer: Niklas Frykholm
publisher: Niklas Frykholm
year: 1995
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
    systemless_version: 13fadea43
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacPatience 2.01 BinHex
      archive on Classic 68K at 800x600. Boots into a dealt Klondyke solitaire
      table, drags the Ace of Clubs from column 4 to the foundation, flips the
      exposed face-down card to reveal the Queen of Spades (Score: 0002), and
      clicks the stock deck to deal three new waste cards over 352 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7840
runtime:
  executable_path: MacPatience 2.01 Folder/MacPatience 2.01
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-patience-201.hqx
    expected_sha256: 7d3765a30a80153ae8ec173dfbc85a563191551c38323c780ae841662f05efa7
    expected_size: 107397
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-patience-201.hqx
    - https://github.com/benletchford/systemless/issues/7840
    license: Shareware
    rights_holder: Niklas Frykholm
    permission: >-
      Author-submitted Info-Mac shareware distribution by Niklas Frykholm
      (nisfrm95@student.umu.se) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded archive containing MacPatience 2.01 (107,397 bytes,
      SHA-256 7d3765a30a80153ae8ec173dfbc85a563191551c38323c780ae841662f05efa7).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mac-patience-201/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7840
    rights_holder: Niklas Frykholm
    permission: >-
      Fresh Systemless capture from the freely redistributable MacPatience 2.01
      Macintosh Info-Mac shareware distribution.
    notes: >-
      480-by-300 content-only Classic 68K gameplay capture showing Klondyke
      solitaire after moving the Ace of Clubs to the foundation, flipping the
      Queen of Spades, and dealing three new cards from the stock, with no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/mac-patience-201.hqx
- https://github.com/benletchford/systemless/issues/7840
---

MacPatience 2.01 is a classic Macintosh solitaire card game collection by Niklas
Frykholm featuring five patience variants: Klondyke, Golf, Fan, Pyramide, and
Hungarian Slammer, with color and monochrome graphics and sampled sound effects.
