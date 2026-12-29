---
id: notadventure-ii
kind: game
title: "Notadventure II"
summary: >-
  1994 classic Macintosh 68K humorous text adventure by David A. Zatz, sending
  you around Bound Brook, New Jersey in search of gold from the Cubic Zirconia
  Cave.
developer: "David A. Zatz"
publisher: "David A. Zatz"
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 371ac2d93
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Notadventure II BinHex
      archive (NotAdventure II/Notadventure II) on 68K at 800x600. Boots
      cleanly to the intro prompt, displays the instructions on responding n
      + Return, renders the interactive inventory button list, and advances
      into the opening Bound Brook farm room on clicking "I wanna keep ALL my
      stuff!" across 350 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9453
runtime:
  executable_path: "NotAdventure II/Notadventure II"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/not-adventure-ii.hqx
    expected_sha256: 438d8adf55246aee3b92bfa5f6ee9bbed9d5aed9a34581680a6f4298f926f573
    expected_size: 90994
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/not-adventure-ii.hqx
    - https://github.com/benletchford/systemless/issues/9453
    license: Freeware
    rights_holder: "David A. Zatz"
    permission: >-
      Classic Macintosh adventure (©1989, 1994 David A. Zatz) submitted to the
      Info-Mac Archive (/info-mac/game/adv/) for public redistribution.
    notes: >-
      Original BinHex archive not-adventure-ii.hqx (90,994 bytes, SHA-256
      438d8adf55246aee3b92bfa5f6ee9bbed9d5aed9a34581680a6f4298f926f573)
      containing NotAdventure II/Notadventure II for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/notadventure-ii/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9453
    license: Freeware
    rights_holder: "David A. Zatz"
    permission: >-
      Fresh Systemless capture from the unchanged Notadventure II Info-Mac
      distribution.
    notes: >-
      438x320 content-only 68K gameplay capture showing Notadventure II's
      interactive inventory screen with item drop buttons.
---

![Notadventure II gameplay](incoming/notadventure-ii/screenshot.png)

**Notadventure II** is a 1994 classic Macintosh humorous text adventure by
David A. Zatz.

Set out on a tongue-in-cheek quest around Bound Brook, New Jersey to recover
gold from the Cubic Zirconia Cave—managing an eclectic inventory of broken
Fiat parts, a 1970 Dodge Superbird ad, and DAZzling coins along the way.
