---
id: star-flick-103
kind: game
title: Star Flick 1.0.3
summary: >-
  Classic Macintosh 68K Star Trek-inspired space arcade shooter by CyberKnight
  Technologies where you pilot a starship across a starfield, dodging and firing at
  enemies and hazards.
developer: CyberKnight Technologies
publisher: CyberKnight Technologies
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 70de83cd0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Star Flick 1.0.3 BinHex archive
      on Classic 68K at 800x600. Boots cleanly into the Star Flick title screen and
      high-score table, opens the key-redefinition dialog on K, starts gameplay on P,
      rotates/thrusts/fires the starship with keypad 4/6/8 and Shift, and animates enemies
      across the starfield over 321 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7818
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: f4c41db7d5e66763545bc6283162316ed087c7e1cce5082a98bddefa1104d3ed
    size_bytes: 484684
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/star-flick-103.hqx
    - https://github.com/benletchford/systemless/issues/7818
    license: Freeware
    rights_holder: CyberKnight Technologies
    permission: >-
      Author-submitted Info-Mac freeware distribution by CyberKnight Technologies
      (sshertzer@aristotle.net) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Star Flick 1.0.3 and bundled
      documentation (484,684 bytes, SHA-256
      f4c41db7d5e66763545bc6283162316ed087c7e1cce5082a98bddefa1104d3ed).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7027469cf67615b6b380d5058473de3b8403ca61d0c8c65b348349401b3dd880
    size_bytes: 5417
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7818
    rights_holder: CyberKnight Technologies
    permission: >-
      Fresh Systemless capture from the freely redistributable Star Flick 1.0.3
      Macintosh Info-Mac distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing the player
      starship, rotating enemies, nebula hazard, score, level, ships remaining, and shield
      bar, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/star-flick-103.hqx
- https://github.com/benletchford/systemless/issues/7818
---

Star Flick 1.0.3 is a classic Macintosh 68K space arcade shooter by CyberKnight
Technologies. Press `P` on the title screen to launch into the starfield (or `K`
to customize controls and `0`-`7` to adjust volume), steer and thrust with the
keypad (`4`/`6`/`8`), raise shields with `0`, and fire with `Shift` against
waves of Star Trek-inspired enemies and hazards.

![Star Flick 1.0.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/70/7027469cf67615b6b380d5058473de3b8403ca61d0c8c65b348349401b3dd880.png)
