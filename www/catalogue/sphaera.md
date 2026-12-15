---
id: sphaera
kind: game
title: Sphaera 1.0
summary: >-
  Fast-paced PowerPC Macintosh Breakout-style freeware arcade game by Shawn
  Henry using Apple DrawSprocket across 10 colorful levels.
developer: Shawn Henry
publisher: Shawn Henry
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: d3ce6e6bc
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Sphaera 1.0 BinHex archive
      on PowerPC at 640x480 8-bit 256-color depth. Boots cleanly to the 3D-shaded
      title and high-scores screen, starts Level 1 via Game -> New Game in
      full-screen DrawSprocket mode, launches the ball on click, and tracks mouse
      paddle movement with live bonus countdown across 260 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7792
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sphaera-10.hqx
    expected_sha256: be642e01fc7edf80ae9a300ac9575243bbb6d3742fab137860cb4463e70ecbb5
    expected_size: 1269628
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sphaera-10.hqx
    - https://github.com/benletchford/systemless/issues/7792
    license: Freeware
    rights_holder: Shawn Henry
    permission: >-
      Author-submitted Info-Mac freeware distribution by Shawn Henry
      (shenry@intranet.ca, August 1999).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC Sphaera 1.0
      application (1,269,628 bytes, SHA-256
      be642e01fc7edf80ae9a300ac9575243bbb6d3742fab137860cb4463e70ecbb5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sphaera/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7792
    rights_holder: Shawn Henry
    permission: >-
      Fresh Systemless capture from the freely redistributable Sphaera 1.0
      Macintosh freeware distribution.
    notes: >-
      640-by-480 full-screen content-only PowerPC gameplay capture showing Level
      1 with the brick wall, white paddle, animated lava floor, live HUD, and no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/sphaera-10.hqx
- https://github.com/benletchford/systemless/issues/7792
---

Sphaera 1.0 is a freeware PowerPC Macintosh Breakout-style arcade game by Shawn
Henry built with Apple's DrawSprocket. Deflect the ball with your mouse-controlled
paddle to shatter brick formations across 10 levels while racking up combo
multipliers and speed bonuses.
