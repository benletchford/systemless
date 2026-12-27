---
id: country-house
kind: game
title: "Country House 1.0"
summary: >-
  Illustrated 2001 classic Macintosh interactive fiction adventure by Eva
  Vikström set in eighteenth-century Sweden, where you inherit the Vila
  country estate and investigate its history.
developer: "Eva Vikström"
publisher: "Eva Vikström"
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: b12d44330
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Country House 1.0
      BinHex archive (Country House 1.0/Country House 1.0) on classic 68K.
      Launches cleanly into the illustrated StoryMaker 1.0 window, accepts
      keyboard command input (continue + Return), and advances the narrative
      across 169 frontend ticks (769 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9301
runtime:
  executable_path: "Country House 1.0/Country House 1.0"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/country-house.hqx
    expected_sha256: 3550c09cf2a7d74838a5960c7c66448c374ad6b1a32946ce44af615b18ca4a55
    expected_size: 188097
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/country-house.hqx
    - https://github.com/benletchford/systemless/issues/9301
    license: Freeware
    rights_holder: "Eva Vikström"
    permission: >-
      Freely redistributable classic Macintosh freeware illustrated
      interactive fiction adventure submitted directly by the author
      (Eva Vikström, eva.vikstrom@epsilon.telenordia.se) to the Info-Mac
      archives (/info-mac/game/).
    notes: >-
      Original BinHex archive containing Country House 1.0 (188,097 bytes,
      SHA-256 3550c09cf2a7d74838a5960c7c66448c374ad6b1a32946ce44af615b18ca4a55).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/country-house/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9301
    rights_holder: "Eva Vikström"
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Country House 1.0 classic Macintosh application.
    notes: >-
      Content-only 544x322 gameplay capture of Country House 1.0 on classic
      68K showing the illustrated StoryMaker 1.0 window after entering the
      command "continue", with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/country-house.hqx
- https://github.com/benletchford/systemless/issues/9301
---

![Country House 1.0 gameplay](incoming/country-house/screenshot.png)

Explore an eighteenth-century Swedish estate in **Country House 1.0** (2001),
an illustrated classic Macintosh interactive fiction adventure by **Eva
Vikström**, built with James Burton's StoryMaker 1.0. Chosen as the sole
heiress to the historic Vila estate, you investigate the manor, study its
grounds, and uncover its past through text commands and clickable scenes.

## Getting Started

- Type `continue` and press **Return** at the `>` prompt to begin reading
  the inheritance story, then type `more` to advance into the estate.
- Explore rooms by typing standard interactive fiction commands or clicking
  objects in the illustration pane.
